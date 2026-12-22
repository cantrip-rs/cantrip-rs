use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, you gain 2 life." (CR 603.6a, 119.3)
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::gain_life_amount::<2>,
        "Constellation — Whenever an enchantment you control enters, you gain 2 life.",
    )],
    ..oracle::NEXUS_WARDENS
};
