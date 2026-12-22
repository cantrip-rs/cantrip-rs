use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have flying." (CR 613.1f, 702.9): every Sliver creature, under either controller, flies.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_flying,
        "All Sliver creatures have flying.",
    )],
    ..oracle::WINGED_SLIVER
};
