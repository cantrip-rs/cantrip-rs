use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("GetMinusTwoMinusTwo", "have the targeted creature get -2/-2 until end of turn?", "Chosen as the ability resolves", "Get -2/-2", "Don't");

/// "When this creature dies, you may have target creature get -2/-2 until end of turn." (CR 603.10a, 608.2b, 611.2a): the target
/// is chosen as the trigger goes on the stack, and the "may" is asked as it resolves. If the creature is no longer a legal target
/// the ability does not resolve at all, so nothing is asked.
fn may_have_target_creature_get_minus_two_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_creature_gets::<-2, -2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, may_have_target_creature_get_minus_two_minus_two, "When this creature dies, you may have target creature get -2/-2 until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::UNDEAD_EXECUTIONER
};
