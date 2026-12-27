use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for an Aura card?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

const AURA_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Aura)]).called("Aura");

/// "When this creature enters, you may search your library for an Aura card, reveal it, put it into your hand, then shuffle."
/// (CR 603.6a, 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, AURA_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, search,
        "When this creature enters, you may search your library for an Aura card, reveal it, put it into your hand, then shuffle.")],
    ..oracle::HELIODS_PILGRIM
};
