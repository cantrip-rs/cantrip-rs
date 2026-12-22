use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "Each creature you control with toughness greater than its power assigns combat damage equal to its toughness rather than its
/// power" (CR 510.1a): the filter is the creatures you control whose toughness is greater than their power.
pub static CARD: CardDef = CardDef {
    damage_by_toughness: &[combat::your_creature_with_toughness_greater_than_power],
    ..oracle::ANCIENT_LUMBERKNOT
};
