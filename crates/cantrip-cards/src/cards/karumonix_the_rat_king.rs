use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands, select, statics};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal any number of Rat cards from among them and put the revealed
/// cards into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4)
fn look_for_rats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::ANY_NUMBER).with(select::subtype_card(Subtype::Rat)).called("Rat");
    look_at_top_select(g, item.controller, item.object, 5, rule, true, Rest::BottomRandom)?;
    Ok(())
}

/// Toxic 1 is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Rat) }>,
        statics::have_toxic::<1>,
        "Other Rats you control have toxic 1.",
    )],
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_rats,
        "When Karumonix enters, look at the top five cards of your library. You may reveal any number of Rat cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::KARUMONIX_THE_RAT_KING
};
