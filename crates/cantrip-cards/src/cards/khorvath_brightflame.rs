use cantrip_api::*;
use cantrip_mechanics::{lands::sub, partner_with, statics};
use cantrip_oracle as oracle;

/// "Knights your team controls have flying and haste." (CR 613.1f, 702.9, 702.10, 205.3m): every Knight under the control of
/// Khorvath's controller, the engine having no team, so "your team" is "you" (CR 102.1). Sylvia Brightspear, a Knight, gains
/// flying and haste; the Knight type is read through the words of Khorvath's text (CR 612.2), in layer 6 (CR 613.1f).
pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!(
        "Sylvia Brightspear",
        "Partner with Sylvia Brightspear (When this creature enters, target player may put Sylvia into their hand from their library, then shuffle.)"
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ sub(Subtype::Knight) }>,
        statics::have_flying_and_haste,
        "Knights your team controls have flying and haste.",
    )],
    ..oracle::KHORVATH_BRIGHTFLAME
};
