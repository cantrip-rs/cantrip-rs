use cantrip_api::*;
use cantrip_mechanics::{lands, provoke, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have provoke." (CR 613.1f, 702.39a): the granted ability is the one `provoke::TRIGGER` prints, so each
/// Sliver creature that attacks may have target creature defending player controls untap and block it if able. Every Sliver
/// creature, under either controller, gets it.
pub static CARD: CardDef = CardDef {
    delayed: &[provoke::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have provoke.",
    )],
    ..oracle::HUNTER_SLIVER
};
