use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X cards, put those cards into your hand, then shuffle." (CR 701.23a-b, 701.24): the cards have
/// no stated quality, so nothing is revealed; the library is shuffled whatever was found, X being 0 included.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::cards(select::up_to(item.x)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::DIABOLIC_REVELATION };
