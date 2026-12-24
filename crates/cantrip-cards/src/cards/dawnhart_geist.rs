use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        effects::gain_life_amount::<2>,
        "Whenever you cast an enchantment spell, you gain 2 life.",
    )],
    ..oracle::DAWNHART_GEIST
};
