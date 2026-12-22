use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Each creature assigns combat damage equal to its toughness rather than its power" (CR 510.1a): every creature, whoever
/// controls it. `filters::creature` is the filter for a creature of any controller, so the card uses it as it is.
pub static CARD: CardDef = CardDef {
    damage_by_toughness: &[filters::creature],
    ..oracle::DORAN_THE_SIEGE_TOWER
};
