use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, destroy target noncreature permanent" (CR 701.8, 603.10a): the target is chosen as the trigger goes
/// on the stack, from any player's noncreature permanents.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::destroy_first_target,
        "When this creature dies, destroy target noncreature permanent.",
    )
    .targets(&[targets::NONCREATURE_PERMANENT])],
    ..oracle::DESTRUCTOR_DRAGON
};
