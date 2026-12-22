use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have vigilance." (CR 613.1f, 702.20): every Sliver creature, under either controller, has vigilance.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_vigilance,
        "All Sliver creatures have vigilance.",
    )],
    ..oracle::SYNCHRONOUS_SLIVER
};
