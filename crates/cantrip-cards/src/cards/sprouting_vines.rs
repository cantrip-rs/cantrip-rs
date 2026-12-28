use cantrip_api::*;
use cantrip_mechanics::{lands, storm};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle" (CR 701.23a, 701.20a, 701.24a): the
/// search may find nothing (CR 701.23b), and the library is shuffled either way. Storm (CR 702.40a) copies it for each spell cast
/// before it this turn.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], resolve),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::SPROUTING_VINES
};
