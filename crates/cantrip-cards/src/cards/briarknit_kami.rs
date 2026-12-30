use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target creature." (CR 603.3d, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        effects::plus_one_counter_on_target,
        "Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BRIARKNIT_KAMI
};
