use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

static HAVE_THEM_SACRIFICE: Question = Question::new(
    "Sacrifice",
    "have the target opponent sacrifice a creature of their choice?",
    "",
    "Have them sacrifice",
    "Don't",
)
.no_default();

/// "When this creature enters, you may have target opponent sacrifice a creature of their choice" (CR 608.2c, 608.2d, 701.21a): the
/// controller is asked whether to have the target opponent sacrifice, and only if they say yes does that opponent sacrifice a
/// creature of their own choice.
fn may_have_target_opponent_sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&HAVE_THEM_SACRIFICE))? {
        target_player_sacrifices_a_creature(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_have_target_opponent_sacrifice_a_creature,
        "When this creature enters, you may have target opponent sacrifice a creature of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PREDATORY_NIGHTSTALKER
};
