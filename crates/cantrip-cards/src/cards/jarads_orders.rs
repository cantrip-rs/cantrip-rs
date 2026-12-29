use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two creature cards and reveal them. Put one into your hand and the other into your graveyard.
/// Then shuffle" (CR 701.23): a lone card found goes into the hand (the ruling); of two, you choose which. The library is
/// shuffled whether or not anything is found (CR 701.24a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| library::search_two_one_into_hand_other_into_graveyard(g, item, select::creature_cards(select::up_to(2)))),
    ..oracle::JARADS_ORDERS
};
