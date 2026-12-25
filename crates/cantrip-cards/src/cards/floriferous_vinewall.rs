use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may reveal a land card from among them and put it into your hand. Put the rest
/// on the bottom of your library in a random order." (CR 401.4, 701.20): the card is taken as it is, not put onto the battlefield.
fn look_for_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 6, (0, 1), true, |c| c.is(CardType::Land), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_land,
        "When this creature enters, look at the top six cards of your library. You may reveal a land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::FLORIFEROUS_VINEWALL
};
