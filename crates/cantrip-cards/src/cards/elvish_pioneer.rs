use cantrip_api::*;
use cantrip_mechanics::{hand, lands, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a basic land card from your hand onto the battlefield tapped." The land is put, not
/// played, so the land drop is not used (CR 305.4); the card is one basic land card of the hand, or none (CR 608.2d).
fn put_basic_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield_tapped(g, item.controller, item.object, |g, c| lands::is_basic_land_card(g, c))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_basic_land_tapped,
        "When this creature enters, you may put a basic land card from your hand onto the battlefield tapped.",
    )],
    ..oracle::ELVISH_PIONEER
};
