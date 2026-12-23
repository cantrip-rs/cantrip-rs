use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, destroy target land" (CR 701.8, 603.10a): the target is chosen as the trigger goes on the stack and is
/// mandatory, so the controller must pick a land even if the only one is their own.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::destroy_first_target, "When this creature dies, destroy target land.")
        .targets(&[targets::LAND])],
    ..oracle::GOBLIN_GARDENER
};
