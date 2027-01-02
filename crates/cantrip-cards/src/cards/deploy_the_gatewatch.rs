use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. Put up to two planeswalker cards from among them onto the battlefield. Put the rest
/// on the bottom of your library in a random order." (CR 701.20, 110.2a). The two enter together; with none to choose from
/// the player has looked at the cards and is asked nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield(g, item.controller, item.object, 7, 2, "planeswalker card", |q, card| q.chars(card).is(CardType::Planeswalker), None, false, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DEPLOY_THE_GATEWATCH };
