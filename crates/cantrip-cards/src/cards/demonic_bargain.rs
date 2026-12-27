use cantrip_api::*;
use cantrip_mechanics::{library, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top thirteen cards of your library, then search your library for a card. Put that card into your hand, then shuffle."
/// (CR 406.2, 701.23, 701.24): face up and as many as there are (CR 609.3), before the search, so none of the exiled cards can be
/// found; the card is one of those left, and is not revealed.
fn exile_thirteen_then_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 13);
    g.exile_all(&top);
    library::search_for_a_card_to_hand(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_thirteen_then_search), ..oracle::DEMONIC_BARGAIN };
