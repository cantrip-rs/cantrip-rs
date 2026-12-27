use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const DRAGON_CREATURE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::CREATURE, select::subtype_card(Subtype::Dragon)],
)
.called("Dragon creature");

/// "Search your library for a Dragon creature card, reveal it, put it into your hand, then shuffle." "Dragon" is read through
/// this spell's words (CR 612.2); the search may find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, DRAGON_CREATURE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::SARKHANS_TRIUMPH };
