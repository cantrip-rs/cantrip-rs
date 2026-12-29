use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_SPELL_YOU_CAST,
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever you cast an enchantment spell, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::CELESTIAL_ANCIENT
};
