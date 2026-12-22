use cantrip_api::*;
use cantrip_mechanics::{flanking, lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have flanking." (CR 613.1f, 702.25a): the granted ability is the one `flanking::TRIGGER` prints, so a
/// creature without flanking that blocks such a creature gets -1/-1 until end of turn. Every Sliver creature, under either
/// controller, gets it.
pub static CARD: CardDef = CardDef {
    delayed: &[flanking::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have flanking.",
    )],
    ..oracle::SIDEWINDER_SLIVER
};
