use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, effects::tap_targets, "At the beginning of your upkeep, tap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::HARRIER_GRIFFIN
};
