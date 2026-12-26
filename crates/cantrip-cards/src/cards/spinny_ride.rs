use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(effects::tap_targets, "Visit — Tap target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SPINNY_RIDE
};
