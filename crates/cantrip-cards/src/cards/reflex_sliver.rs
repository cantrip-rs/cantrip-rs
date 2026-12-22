use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have haste." (CR 613.1f, layer 6): every Sliver creature on the battlefield, under either player's
/// control, this one among them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_haste,
        "All Sliver creatures have haste.",
    )],
    ..oracle::REFLEX_SLIVER
};
