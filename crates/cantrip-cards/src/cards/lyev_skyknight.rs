use cantrip_api::*;
use cantrip_mechanics::{detain, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        detain::detain_targets,
        "When this creature enters, detain target nonland permanent an opponent controls.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::LYEV_SKYKNIGHT
};
