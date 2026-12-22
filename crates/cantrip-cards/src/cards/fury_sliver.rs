use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have double strike." (CR 613.1f, 702.4): every Sliver creature, under either controller, this one among them,
/// the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_double_strike,
        "All Sliver creatures have double strike.",
    )],
    ..oracle::FURY_SLIVER
};
