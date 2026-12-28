use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal those cards, and put one onto the battlefield tapped and the other
/// into your hand. Shuffle, then scry 1." (CR 701.23, 701.20, 701.24, 701.22, 608.2c): the search and its shuffle are done in full,
/// and the scry 1 looks at the library as shuffled. Kodama's Reach prints the search without the scry.
fn search_then_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, select::basic_land_cards(select::up_to(2)))?;
    g.end_sentence();
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_then_scry_one),
    ..oracle::PEREGRINATION
};
