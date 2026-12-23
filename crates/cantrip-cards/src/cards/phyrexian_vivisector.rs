use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies, scry 1" (CR 701.22a, 603.10a): each creature is its own event, so several dying
/// together trigger once each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_DIES,
        effects::scry_one,
        "Whenever a creature you control dies, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )],
    ..oracle::PHYREXIAN_VIVISECTOR
};
