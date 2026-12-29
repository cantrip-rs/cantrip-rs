use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const DRAIN: Question = Question::new("LoseLife", "have the target opponent lose 1 life?", "", "Lose 1 life", "Don't");

/// "You may have target opponent lose 1 life." (CR 603.5, 608.2b, 119.3)
fn may_have_target_lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DRAIN))? {
        g.lose_life(opponent, 1);
    }
    Ok(())
}

/// "Whenever an artifact is put into a graveyard from the battlefield" (CR 603.10a): anyone's artifact, a token too, and this
/// creature's own look back if it leaves at the same time (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD,
        may_have_target_lose_1_life,
        "Whenever an artifact is put into a graveyard from the battlefield, you may have target opponent lose 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DISCIPLE_OF_THE_VAULT
};
