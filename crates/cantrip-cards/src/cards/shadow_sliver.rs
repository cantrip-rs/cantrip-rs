use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have shadow." (CR 702.28): every Sliver creature, under either controller.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_shadow,
        "All Sliver creatures have shadow.",
    )],
    ..oracle::SHADOW_SLIVER
};
