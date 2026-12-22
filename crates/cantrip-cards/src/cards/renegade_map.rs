use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle" (CR 701.23). The quality
/// "basic land card" lets the player find none (CR 701.23b); the library is shuffled either way.
fn search_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    // "This artifact enters tapped."
    enters: Some(mana::enters_tapped),
    abilities: &[ability(cost("{T}").and(SACRIFICE_THIS), search_basic_land, "{T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.")],
    ..oracle::RENEGADE_MAP
};
