use cantrip_api::*;
use cantrip_mechanics::{lands::sub, library, select};
use cantrip_oracle as oracle;

const FOREST_OR_PLAINS_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ sub(Subtype::Forest) }, { sub(Subtype::Plains) }>()],
)
.called("Forest or Plains");

/// "Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle." A nonbasic Forest or
/// Plains is found too, both words read through this spell's (CR 612.2); the search may find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, FOREST_OR_PLAINS_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::SAFEWRIGHT_QUEST };
