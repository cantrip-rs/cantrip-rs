use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards and reveal them. Put one into your hand and the other into your graveyard.
/// Then shuffle" (CR 701.23): up to two basic lands. A lone one found goes into the hand; of two, you choose which goes into the
/// hand and the other goes into the graveyard. The library is shuffled whether or not anything is found (CR 701.24a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| library::search_two_one_into_hand_other_into_graveyard(g, item, select::basic_land_cards(select::up_to(2)))),
    ..oracle::FORK_IN_THE_ROAD
};
