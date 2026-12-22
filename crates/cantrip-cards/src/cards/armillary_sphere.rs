use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle" (CR 701.23): up to
/// two, so the search may find fewer or none (CR 701.23b). Those found are revealed (CR 701.20a) and go to
/// the hand, and the library is shuffled either way (CR 701.24a).
fn search_up_to_two_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::basic_land_cards(select::up_to(2)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}").and(SACRIFICE_THIS), search_up_to_two_basic_lands, "{2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.")],
    ..oracle::ARMILLARY_SPHERE
};
