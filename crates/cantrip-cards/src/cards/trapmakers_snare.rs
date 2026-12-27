use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const TRAP_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Trap)]).called("Trap");

/// "Search your library for a Trap card, reveal it, put it into your hand, then shuffle." The search may find nothing (CR
/// 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, TRAP_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::TRAPMAKERS_SNARE };
