use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        copy::copy_that_spell_nonlegendary,
        "Time Lord's Prerogative — Whenever you cast a historic spell, copy it, except the copy isn't legendary. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::THE_SIXTH_DOCTOR
};
