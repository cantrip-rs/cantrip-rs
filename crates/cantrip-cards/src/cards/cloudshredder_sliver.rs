use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have flying and haste." (CR 613.1f, layer 6): each Sliver creature you control, this one
/// among them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_flying_and_haste,
        "Sliver creatures you control have flying and haste.",
    )],
    ..oracle::CLOUDSHREDDER_SLIVER
};
