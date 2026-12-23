use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, scry 1" (CR 503.1a, 701.22a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::scry_one,
        "At the beginning of your upkeep, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )],
    ..oracle::GEIST_OF_THE_ARCHIVES
};
