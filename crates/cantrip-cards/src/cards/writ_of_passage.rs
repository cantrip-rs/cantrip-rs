use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, targets, triggers};
use cantrip_oracle as oracle;

fn has_power_2_or_less(q: &dyn Query, creature: ObjectId) -> bool {
    q.chars(creature).power.is_some_and(|power| power <= 2)
}

/// "Whenever enchanted creature attacks, if its power is 2 or less" (CR 508.1m, 603.4): the "if" is about the creature that
/// attacked, the trigger's subject, so it is asked here and again of that creature as the ability resolves.
fn enchanted_creature_attacks_with_power_2_or_less(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::attached_creature_attacks_subject(q, source, event).filter(|fired| fired.subject.object().is_some_and(|it| has_power_2_or_less(q, it)))
}

/// "It can't be blocked this turn" (CR 509.1b), if its power is still 2 or less (CR 603.4): the creature that attacked, though the
/// Aura may have left it since. An effect on the creature, not an ability it gains (CR 113.1a).
fn it_cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacker) = item.subject.object().filter(|&it| has_power_2_or_less(g, it)) {
        g.add_effect(item.object, attacker, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(
            when(EventMask::ATTACKS, enchanted_creature_attacks_with_power_2_or_less),
            it_cant_be_blocked_this_turn,
            "Whenever enchanted creature attacks, if its power is 2 or less, it can't be blocked this turn.",
        ),
        forecast::ability(
            "Forecast \u{2014} {1}{U}, Reveal this card from your hand: Target creature with power 2 or less can't be blocked this turn. (Activate only during your upkeep and only once each turn.)",
            cost("{1}{U}"),
            &[targets::CREATURE_WITH_POWER_2_OR_LESS],
            effects::target_creature_cant_be_blocked_this_turn,
        ),
    ],
    ..oracle::WRIT_OF_PASSAGE
};
