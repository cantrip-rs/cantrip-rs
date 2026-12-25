use cantrip_api::*;
use cantrip_mechanics::{effects, metalcraft, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand" (CR 400.3): nothing happens if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "Metalcraft — When this creature enters, if you control three or more artifacts, return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])
    .condition(metalcraft)],
    ..oracle::LUMENGRID_DRAKE
};
