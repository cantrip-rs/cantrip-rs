use cantrip_api::*;
use cantrip_mechanics::{frenzy, lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have frenzy 1." (CR 613.1f, 702.68a): every Sliver creature, under either controller, has the
/// ability itself, and two Frenzy Slivers give two instances (CR 702.68b).
pub static CARD: CardDef = CardDef {
    delayed: &[frenzy::trigger::<1>("Frenzy 1 (Whenever this creature attacks and isn't blocked, it gets +1/+0 until end of turn.)")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have frenzy 1.",
    )],
    ..oracle::FRENZY_SLIVER
};
