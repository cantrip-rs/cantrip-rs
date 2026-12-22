use cantrip_api::*;
use cantrip_mechanics::{double, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this creature or another enchantment you control enters, double target creature's power and
/// toughness until end of turn." (CR 603.6a, 701.10a-c): +X/+Y for the power X and toughness Y it has as the ability resolves
/// (the rulings), so a power below zero is doubled too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        double::target_creatures_power_and_toughness,
        "Constellation — Whenever this creature or another enchantment you control enters, double target creature's power and toughness until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NYLEAS_COLOSSUS
};
