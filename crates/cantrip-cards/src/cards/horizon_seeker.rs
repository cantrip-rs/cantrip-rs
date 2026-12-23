use cantrip_api::*;
use cantrip_mechanics::{boast, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle." (CR 701.23) The search is
/// `lands::search_basic_land_to_hand`: one basic land or none, and the library is shuffled either way.
fn search_for_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

/// "Boast — {1}{G}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle." (Activate only if
/// this creature attacked this turn and only once each turn.) The timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{G}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{G}"),
        &[],
        search_for_a_basic_land,
    )],
    ..oracle::HORIZON_SEEKER
};
