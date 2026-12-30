use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an enchantment spell, put a +1/+1 counter on this creature." (CR 603.2, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        effects::plus_one_counter_on_this,
        "Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.",
    )],
    ..oracle::BLESSED_SPIRITS
};
