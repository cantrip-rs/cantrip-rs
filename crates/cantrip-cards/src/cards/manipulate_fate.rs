use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Search your library for three cards, exile them, then shuffle. Draw a card." (CR 701.23a, 701.23d, 701.13a, 701.24a): three
/// cards of any kind, or all there are when the library has fewer. They are exiled together, the library is shuffled even when none
/// is found, and then the controller draws.
fn search_exile_shuffle_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_exile_and_shuffle(g, item, select::cards(select::as_many_as_can(3)))?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_exile_shuffle_and_draw),
    ..oracle::MANIPULATE_FATE
};
