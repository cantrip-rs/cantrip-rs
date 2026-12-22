use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have menace." (CR 613.1f, 702.111): every Sliver creature, under either controller, has menace.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_menace,
        "All Sliver creatures have menace.",
    )],
    ..oracle::TWO_HEADED_SLIVER
};
