use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, destroy target Wall." (CR 603.10a, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::destroy_first_target, "When this creature dies, destroy target Wall.").targets(&[targets::WALL])],
    ..oracle::GOBLIN_MASONS
};
