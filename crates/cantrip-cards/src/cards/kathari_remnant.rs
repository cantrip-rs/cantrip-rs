use cantrip_api::*;
use cantrip_mechanics::{regenerate, triggers};
use cantrip_oracle as oracle;

/// "{B}: Regenerate this creature." (CR 701.19a) and "Cascade" (CR 702.85a): the regeneration shield is the core's.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
    ],
    ..oracle::KATHARI_REMNANT
};
