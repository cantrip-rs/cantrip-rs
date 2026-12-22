use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have reach." (CR 613.1f, 702.17): every Sliver creature, under either controller, has reach.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_reach,
        "All Sliver creatures have reach.",
    )],
    ..oracle::SPINNERET_SLIVER
};
