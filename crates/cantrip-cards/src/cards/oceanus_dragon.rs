use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, goad::tap_and_goad_targets, "When this creature enters, tap target creature an opponent controls. Goad it.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::OCEANUS_DRAGON
};
