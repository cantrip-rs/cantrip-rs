use cantrip_api::*;
use cantrip_mechanics::{exploit, library, select};
use cantrip_oracle as oracle;

/// The optional search (CR 701.23): the choice is made as the ability resolves (CR 603.5), before any search; a declined search
/// finds and shuffles nothing.
const SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library for a card?",
    "Put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When Sidisi exploits a creature, you may search your library for a card, put it into your hand, then shuffle."
fn may_search_for_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &SEARCH)? {
        library::find_to_hand(g, item.controller, item.object, select::CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            may_search_for_a_card,
            "When Sidisi exploits a creature, you may search your library for a card, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::SIDISI_UNDEAD_VIZIER
};
