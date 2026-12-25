use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), effects::tap_targets, "{1}{W}: Tap target creature blocking this creature.")
        .targets(&[targets::CREATURE_BLOCKING_SOURCE])],
    ..oracle::MASTER_OF_ARMS
};
