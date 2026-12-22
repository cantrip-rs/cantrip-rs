use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "All Sliver creatures have defender." (CR 702.3) and "All Slivers have "When this permanent enters, draw a card."" (CR 603.6a):
/// both under either controller, the second for a Sliver that is no creature too. The ability is the entering Sliver's own, so its
/// controller draws.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this permanent enters, draw a card.")],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::have_defender,
            "All Sliver creatures have defender.",
        ),
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::grant_delayed_ability,
            "All Slivers have \"When this permanent enters, draw a card.\"",
        ),
    ],
    ..oracle::DORMANT_SLIVER
};
