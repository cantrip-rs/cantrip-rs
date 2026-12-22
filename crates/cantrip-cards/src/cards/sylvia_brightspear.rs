use cantrip_api::*;
use cantrip_mechanics::{lands::sub, partner_with, statics};
use cantrip_oracle as oracle;

/// "Dragons your team controls have double strike." (CR 613.1f, 702.4, 205.3m): every Dragon under the control of Sylvia's
/// controller, the engine having no team, so "your team" is "you" (CR 102.1). Keywords are granted in layer 6 (CR 613.1f), and
/// the Dragon type is read through the words of Sylvia's text (CR 612.2); Khorvath Brightflame, a Dragon, gains double strike.
pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!(
        "Khorvath Brightflame",
        "Partner with Khorvath Brightflame (When this creature enters, target player may put Khorvath into their hand from their library, then shuffle.)"
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ sub(Subtype::Dragon) }>,
        statics::have_double_strike,
        "Dragons your team controls have double strike.",
    )],
    ..oracle::SYLVIA_BRIGHTSPEAR
};
