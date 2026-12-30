use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select};
use cantrip_oracle as oracle;

/// "Draw two cards, then shuffle a card from your hand into your library." (CR 121.1, 701.24a): the two cards are drawn first, then
/// the controller chooses one card in their hand, which goes into their library and the library is shuffled. With an empty hand
/// there is no card to choose and the library isn't shuffled (its ruling of 2010-06-15, CR 101.3).
fn draw_two_then_shuffle_one_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOnLibrary, hand, select::cards(select::as_many_as_can(1)))?;
    if !chosen.is_empty() {
        library::shuffle_cards_into_library(g, item.controller, &chosen);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_two_then_shuffle_one_from_hand), ..oracle::SEE_BEYOND };
