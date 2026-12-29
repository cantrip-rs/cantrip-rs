use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Search your library for two cards. Put one into your hand and the other into your graveyard. Then shuffle." (CR 701.23,
/// 701.24a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_two_cards_one_into_hand_other_into_graveyard),
    ..oracle::FINAL_PARTING
};
