use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "All Slivers have shroud." (CR 613.1f, 702.18): every Sliver permanent, creature or not, under either controller, this one among
/// them, the type read through the words of the source's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::have_shroud,
        "All Slivers have shroud. (They can't be the targets of spells or abilities.)",
    )],
    ..oracle::CRYSTALLINE_SLIVER
};
