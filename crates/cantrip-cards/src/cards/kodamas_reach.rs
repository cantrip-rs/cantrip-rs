use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal those cards, put one onto the battlefield tapped and the other
/// into your hand, then shuffle." (CR 701.23, 701.20, 701.24.) Its Arcane subtype is its type line's (CR 205.3k).
fn search_up_to_two_basics(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, select::basic_land_cards(select::up_to(2)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_up_to_two_basics),
    ..oracle::KODAMAS_REACH
};
