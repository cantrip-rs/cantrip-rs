use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures get +1/+1." (CR 613.4c, layer 7c): every Sliver creature on the battlefield, under either player's
/// control, this one among them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::plus_pt::<1, 1>,
        "All Sliver creatures get +1/+1.",
    )],
    ..oracle::MUSCLE_SLIVER
};
