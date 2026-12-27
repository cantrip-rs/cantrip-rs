use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const BASIC_LAND_OR_GATE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::basic_land_or_subtype(Subtype::Gate)],
)
.called("basic land or Gate");

/// "Search your library for a basic land card or Gate card, reveal it, put it into your hand, then shuffle." The search may
/// find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, BASIC_LAND_OR_GATE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::OPEN_THE_GATES };
