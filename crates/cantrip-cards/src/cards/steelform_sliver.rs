use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Sliver creatures you control get +0/+1." (CR 613.4c, layer 7c): every Sliver creature its controller controls, this one
/// among them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::plus_pt::<0, 1>,
        "Sliver creatures you control get +0/+1.",
    )],
    ..oracle::STEELFORM_SLIVER
};
