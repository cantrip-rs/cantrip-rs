use cantrip_api::*;
use cantrip_mechanics::{library, select, storm};
use cantrip_oracle as oracle;

/// "Search your library for a Dragon permanent card, put it onto the battlefield, then shuffle" (CR 701.23, 701.24): one Dragon
/// card that is a permanent card (CR 110.4), put onto the battlefield, and the library is shuffled whether or not one is found.
/// Storm (CR 702.40a) copies the spell for each spell cast before it this turn, and each copy makes its own search, so each copy
/// can find a Dragon too.
fn search_for_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::subtype_card(Subtype::Dragon)).with(select::PERMANENT_CARD);
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_a_dragon),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::DRAGONSTORM
};
