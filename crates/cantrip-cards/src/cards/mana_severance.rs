use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for any number of land cards, exile them, then shuffle." (CR 701.23a, 701.13a, 701.24a): any number of
/// land cards, zero included, all exiled together; the library is shuffled even when none is found.
fn search_lands_exile_and_shuffle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_exile_and_shuffle(g, item, select::land_cards(select::ANY_NUMBER))
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_lands_exile_and_shuffle), ..oracle::MANA_SEVERANCE };
