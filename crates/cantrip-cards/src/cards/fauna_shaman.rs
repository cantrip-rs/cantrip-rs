use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a creature card, reveal it, put it into your hand, then shuffle" (CR 701.23): the search may find
/// nothing (CR 701.23b).
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::CREATURE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}").and(discard(1, targets::filters::creature)),
        fetch,
        "{G}, {T}, Discard a creature card: Search your library for a creature card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::FAUNA_SHAMAN
};
