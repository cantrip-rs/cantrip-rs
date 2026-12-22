use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature you control assigns combat damage equal to its toughness rather than its power" (CR 510.1a): the creatures
/// you control, not an opponent's.
pub static CARD: CardDef = CardDef {
    damage_by_toughness: &[statics::creature_you_control],
    ..oracle::BELLIGERENT_BRONTODON
};
