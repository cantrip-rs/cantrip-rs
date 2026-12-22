use cantrip_api::*;
use cantrip_mechanics::{absorb, lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have absorb 1." (CR 613.1f, 702.64a): every Sliver creature, under either controller, has the
/// ability and can lose it. Two Lymph Slivers give each two instances, which apply separately (CR 702.64c).
pub static CARD: CardDef = CardDef {
    delayed: &[absorb::absorb(1, "Absorb 1 (If a source would deal damage to this creature, prevent 1 of that damage.)")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have absorb 1.",
    )],
    ..oracle::LYMPH_SLIVER
};
