use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Assassin creature card from your graveyard" (CR 115.1, 205.3m), the type read through the Saga's words (CR 612.2).
const ASSASSIN_CREATURE_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(|q, asker, t| {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Assassin])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature))
});

/// "Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it." (CR 603.7b): a delayed ability for the rest
/// of the turn, triggering once for each Assassin.
fn whenever_an_assassin_attacks_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::destroy_first_target, "I \u{2014} Destroy target tapped creature an opponent controls.")
            .targets(&[targets::TAPPED_CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(2, whenever_an_assassin_attacks_this_turn, "II \u{2014} Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it."),
        chapter(
            3,
            effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::PlusOne as usize }, 1>,
            "III \u{2014} Return target Assassin creature card from your graveyard to the battlefield with an additional +1/+1 counter on it.",
        )
        .targets(&[ASSASSIN_CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Assassin) }>),
        effects::plus_one_counter_on_that_permanent,
        "Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it.",
    )],
    ..oracle::THE_REVELATIONS_OF_EZIO
};
