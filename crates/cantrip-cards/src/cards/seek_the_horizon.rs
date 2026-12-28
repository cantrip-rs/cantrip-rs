use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three basic land cards, reveal them, put them into your hand, then shuffle" (CR 701.23): fewer may be
/// found, or none (CR 701.23b), and the library is shuffled either way.
fn search_for_three_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::basic_land_cards(select::up_to(3)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_three_basic_lands),
    ..oracle::SEEK_THE_HORIZON
};
