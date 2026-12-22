use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Slivers are colorless." (CR 105.2c, 613.1e, layer 5): every Sliver permanent, creature or not, under either controller, this
/// one among them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Color,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::colorless,
        "All Slivers are colorless.",
    )],
    ..oracle::GHOSTFLAME_SLIVER
};
