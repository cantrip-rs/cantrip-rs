use cantrip_api::*;
use cantrip_mechanics::{library::find_to_hand, select::{creature_cards, up_to, DIFFERENT_NAMES}};
use cantrip_oracle as oracle;

/// "Search your library for up to two creature cards with different names, reveal them, put them into your hand, then shuffle"
/// (CR 701.23, 701.23b, 701.24a, 201.2b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, creature_cards(up_to(2)).with(DIFFERENT_NAMES), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::SHARED_SUMMONS };
