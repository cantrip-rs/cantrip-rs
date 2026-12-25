use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "LoseFlying",
    "have the targeted creature lose flying until end of turn?",
    "Chosen as the ability resolves",
    "Lose flying",
    "Don't",
);

/// "Whenever this creature attacks, you may have target creature lose flying until end of turn" (CR 603.1, 608.2d, 611.2a): the target is
/// chosen as the trigger goes on the stack and the "may" is asked as it resolves. Only if the player accepts does the target lose flying,
/// and the effect does nothing if the target has left (CR 608.2b).
fn may_have_target_creature_lose_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::first_target_loses_flying(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_have_target_creature_lose_flying,
        "Whenever this creature attacks, you may have target creature lose flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KINSCAER_HARPOONIST
};
