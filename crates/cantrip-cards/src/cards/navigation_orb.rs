use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards and/or Gate cards, reveal those cards, put one onto the battlefield
/// tapped and the other into your hand, then shuffle" (CR 701.23): up to two, any mix of the two (CR 701.23b, 205.3i). The
/// one that enters is put onto the battlefield tapped; the other goes into the hand. Both are revealed
/// (CR 701.20a), and the library is shuffled whether or not any is found (CR 701.24a).
fn search_basic_land_or_gate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(2)).with(select::basic_land_or_subtype(Subtype::Gate)).called("basic land or Gate");
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}").and(SACRIFICE_THIS), search_basic_land_or_gate, "{2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards and/or Gate cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle.")],
    ..oracle::NAVIGATION_ORB
};
