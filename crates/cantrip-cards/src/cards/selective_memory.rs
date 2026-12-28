use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for any number of nonland cards, exile them, then shuffle." (CR 701.23a, 701.13a, 701.24a): any number
/// of nonland cards, zero included, all exiled together; the library is shuffled even when none is found.
fn search_nonland_exile_and_shuffle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = select::Selection::of(select::ANY_NUMBER, &[select::NONLAND]).called("nonland card");
    library::search_exile_and_shuffle(g, item, nonland)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_nonland_exile_and_shuffle),
    ..oracle::SELECTIVE_MEMORY
};
