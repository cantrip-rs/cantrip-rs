use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::tap_targets, "When this creature enters, tap up to two target creatures your opponents control.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, 2)])],
    ..oracle::INTRUSIVE_PACKBEAST
};
