use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        regenerate::target_effect,
        "Whenever you cast a Spirit or Arcane spell, regenerate target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HORIZON_SEED
};
