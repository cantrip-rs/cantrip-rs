use cantrip_api::*;
use cantrip_mechanics::{absorb, lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have absorb 1." (CR 613.1f, 702.64a): every Sliver creature, under either controller, has the
/// ability and can lose it; the prevention protects the creatures that have it (`absorb::granted`). Two Lymph Slivers
/// prevent 1 each (CR 702.64c).
pub static CARD: CardDef = CardDef {
    delayed: &[absorb::ability("Absorb 1 (If a source would deal damage to this creature, prevent 1 of that damage.)")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have absorb 1.",
    )],
    preventions: &[absorb::granted::<1>("prevents 1 of the damage dealt to each Sliver creature")],
    ..oracle::LYMPH_SLIVER
};
