use cantrip_api::*;
use cantrip_mechanics::library::{self, BottomOrder};
use cantrip_oracle as oracle;

/// "Choose land or nonland. Reveal cards from the top of your library until you reveal a card of the chosen kind. Put that card
/// into your hand and the rest on the bottom of your library in a random order" (CR 701.20, 401.4): the shared reveal, the
/// rest going in a random order (`BottomOrder::Random`). The choice is between the card's two labels.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    library::reveal_until_land_or_nonland(g, item.controller, item.object, card, BottomOrder::Random)
}

pub static CARD: CardDef = CardDef {
    labels: &["Land", "Nonland"],
    spell: spell(&[], effect),
    ..oracle::ABUNDANT_HARVEST
};
