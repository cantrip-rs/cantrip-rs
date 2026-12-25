use cantrip_api::*;
use cantrip_mechanics::{detain, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        detain::detain_targets,
        "When this creature enters, detain up to two target creatures your opponents control.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 2)])],
    ..oracle::AZORIUS_JUSTICIAR
};
