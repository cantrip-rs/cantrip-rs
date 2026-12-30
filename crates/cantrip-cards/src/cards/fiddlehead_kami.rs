use cantrip_api::*;
use cantrip_mechanics::{regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        regenerate::this_effect,
        "Whenever you cast a Spirit or Arcane spell, regenerate this creature.",
    )],
    ..oracle::FIDDLEHEAD_KAMI
};
