use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Up to two enchantment cards" (CR 205.2a), either of which may be left unfound (CR 701.23b).
const TWO_ENCHANTMENTS: Selection = Selection::of(select::up_to(2), &[select::ENCHANTMENT]).called("enchantment");

/// "Search your library for up to two enchantment cards, reveal them, put them into your hand, then shuffle" (CR 701.23).
fn search_two_enchantments_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, TWO_ENCHANTMENTS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_two_enchantments_to_hand), ..oracle::PLEA_FOR_GUIDANCE };
