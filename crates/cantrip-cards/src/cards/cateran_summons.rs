use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a Mercenary card, reveal that card, put it into your hand, then shuffle" (CR 701.23a, 701.20a,
/// 701.24a): any Mercenary, whatever its type or mana value, and the search may find nothing (CR 701.23b).
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::subtype_card(Subtype::Mercenary));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::CATERAN_SUMMONS };
