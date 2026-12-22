use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, target creature gets +1/+1 until end of turn." (CR 603.6a, 611.2a)
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::target_creature_gets::<1, 1>,
        "Constellation — Whenever an enchantment you control enters, target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PIOUS_WAYFARER
};
