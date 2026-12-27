use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{self, up_to};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a Goblin card?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

const GOBLIN_CARD: select::Selection = select::Selection::of(up_to(1), &[select::subtype_card(Subtype::Goblin)]).called("Goblin");

/// You may search your library for a Goblin card, reveal that card, put it into your hand, then shuffle (CR 701.23). The
/// "may" is asked first; declining skips the search and the shuffle. A Goblin card is any card with the subtype Goblin
/// (a changeling in the library is one), the type read through this card's words (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, GOBLIN_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, search, "When this creature enters, you may search your library for a Goblin card, reveal that card, put it into your hand, then shuffle.")],
    ..oracle::GOBLIN_MATRON
};
