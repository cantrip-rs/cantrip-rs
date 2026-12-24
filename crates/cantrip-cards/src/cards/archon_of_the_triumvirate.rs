use cantrip_api::*;
use cantrip_mechanics::{detain, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        detain::detain_targets,
        "Whenever this creature attacks, detain up to two target nonland permanents your opponents control.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.between(0, 2)])],
    ..oracle::ARCHON_OF_THE_TRIUMVIRATE
};
