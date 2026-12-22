use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have trample." (CR 613.1f, 702.19): every Sliver creature, under either controller, has trample.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_trample,
        "All Sliver creatures have trample.",
    )],
    ..oracle::BATTERING_SLIVER
};
