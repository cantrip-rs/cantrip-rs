use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with mana value equal to that spell's mana value" (CR 115.1, 202.3): judged against the triggering spell's
/// mana value as the trigger is put on the stack and again as it resolves (CR 608.2b).
fn creature_with_that_spells_mana_value(q: &dyn Query, _: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(creature), Target::Object(spell)) => {
            targets::permanent(q, creature) && q.chars(creature).is(CardType::Creature) && q.mana_value(creature) == q.mana_value(spell)
        }
        _ => false,
    }
}

const GAIN: Question = Question::new("Gain", "gain control of the target creature until end of turn?", "Until the end of this turn", "Gain control", "Leave it");

/// "You may gain control of target creature ... until end of turn." (CR 603.5, 613.1b): nothing if the target is no longer
/// legal (CR 608.2b) or the controller declines.
fn may_gain_control_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN))? {
        g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::spirit_or_arcane_spell_you_cast_about_it),
        may_gain_control_until_end_of_turn,
        "Whenever you cast a Spirit or Arcane spell, you may gain control of target creature with that spell's mana value until end of turn.",
    )
    .targets(&[target(creature_with_that_spells_mana_value)])],
    ..oracle::SKYFIRE_KIRIN
};
