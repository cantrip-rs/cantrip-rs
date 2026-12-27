use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for an instant or sorcery card, reveal it, put it into your hand, then shuffle." The search may
/// find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::instant_or_sorcery_cards(select::up_to(1)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::SOLVE_THE_EQUATION };
