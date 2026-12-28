use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_graveyard};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for any number of Spirit cards?", "Put them into your graveyard, then shuffle", "Search", "Don't search");

const SPIRIT_CARDS: Selection = select::Selection::of(select::ANY_NUMBER, &[select::subtype_card(Subtype::Spirit)]).called("Spirit");

/// "When Iname enters, you may search your library for any number of Spirit cards, put them into your graveyard, then shuffle."
/// (CR 603.2, 701.23a, 701.24a): asked first, so a declined search shuffles nothing; any number of Spirits, zero included.
fn may_search_spirits_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_graveyard(g, item.controller, item.object, SPIRIT_CARDS)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_search_spirits_to_graveyard,
        "When Iname enters, you may search your library for any number of Spirit cards, put them into your graveyard, then shuffle.",
    )],
    ..oracle::INAME_DEATH_ASPECT
};
