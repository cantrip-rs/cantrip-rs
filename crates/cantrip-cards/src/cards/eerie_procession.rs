use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const ARCANE_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Arcane)]).called("Arcane");

/// "Search your library for an Arcane card, reveal that card, put it into your hand, then shuffle." (CR 701.23, 701.20a,
/// 701.24a): an Arcane card is any card with the subtype Arcane (CR 205.3); the search may find nothing (CR 701.23b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, ARCANE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EERIE_PROCESSION };
