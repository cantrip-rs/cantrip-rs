use cantrip_api::*;
use cantrip_mechanics::{lands, poisonous, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have poisonous 1." (CR 613.1f, 702.70a): every Sliver creature, under either controller, has the
/// ability itself, so its own combat damage triggers it, and two Virulent Slivers give two instances (CR 702.70b).
pub static CARD: CardDef = CardDef {
    delayed: &[poisonous::trigger::<1>(
        "Poisonous 1 (Whenever this creature deals combat damage to a player, that player gets a poison counter.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have poisonous 1.",
    )],
    ..oracle::VIRULENT_SLIVER
};
