use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{self, up_to};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for up to two creature cards with mana value 1 or less?", "Reveal them and put them into your hand, then shuffle", "Search", "Don't search");

/// "You may search your library for up to two creature cards with mana value 1 or less, reveal them, put them into your hand,
/// then shuffle" (CR 701.23): the "may" is asked first, and declining skips the search and the shuffle; up to two may be found,
/// none included (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, select::creature_cards(up_to(2)).with(select::mana_value_at_most(1)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, search, "When this creature enters, you may search your library for up to two creature cards with mana value 1 or less, reveal them, put them into your hand, then shuffle.")],
    ..oracle::RANGER_OF_EOS
};
