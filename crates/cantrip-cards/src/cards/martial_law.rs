use cantrip_api::*;
use cantrip_mechanics::{detain, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        detain::detain_targets,
        "At the beginning of your upkeep, detain target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::MARTIAL_LAW
};
