use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three creature cards, reveal them, then shuffle and put those cards on top in any order." (CR
/// 701.23, 701.20a, 701.24b, 401.4): the cards are revealed, their order is chosen by the searcher alone.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, select::creature_cards(select::up_to(3)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::CONGREGATION_AT_DAWN };
