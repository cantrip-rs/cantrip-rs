use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, put them onto the battlefield, then shuffle" (CR 701.23): fewer may be
/// found, or none, and the library is shuffled either way.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(2)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}, {T}").and(discard_cards(1)).and(sacrifice(1, targets::filters::land)),
        fetch,
        "{2}{U}, {T}, Discard a card, Sacrifice a land: Search your library for up to two basic land cards, put them onto the battlefield, then shuffle.",
    )],
    ..oracle::DREAMSCAPE_ARTIST
};
