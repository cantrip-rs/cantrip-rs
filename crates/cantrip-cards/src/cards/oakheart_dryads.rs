use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, target creature gets +1/+1 until end of turn."
    // (CR 603.6a, 700.7, 611.2a): one ability; this creature whatever it is as it enters, or another enchantment under your control.
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::target_creature_gets::<1, 1>,
        "Constellation — Whenever this creature or another enchantment you control enters, target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OAKHEART_DRYADS
};
