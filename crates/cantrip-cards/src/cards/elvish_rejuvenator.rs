use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the
/// rest on the bottom of your library in a random order." (CR 401.4, 701.20): the land enters tapped, the cards not
/// put onto the battlefield go to the bottom at random.
fn look_for_a_land_to_put_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 5, select::LAND_CARD, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_land_to_put_tapped,
        "When this creature enters, look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::ELVISH_REJUVENATOR
};
