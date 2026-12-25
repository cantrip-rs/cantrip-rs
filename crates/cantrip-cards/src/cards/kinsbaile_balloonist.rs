use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "GainFlying",
    "have the targeted creature gain flying until end of turn?",
    "Chosen as the ability resolves",
    "Gain flying",
    "Don't",
);

/// "You may have target creature gain flying until end of turn" (CR 608.2d, 611.2a): the target is chosen as the trigger goes on
/// the stack, and the "may" is asked as it resolves.
fn may_have_target_creature_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::first_target_gains_flying(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_have_target_creature_gain_flying,
        "Whenever this creature attacks, you may have target creature gain flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KINSBAILE_BALLOONIST
};
