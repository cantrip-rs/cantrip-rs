use cantrip_api::*;
use cantrip_mechanics::{exert, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        library::exile_top_two_cards_play_until_end_of_next_turn,
        "You may exert Anep as it attacks. When you do, exile the top two cards of your library. Until the end of your next turn, you may play those cards.",
    )],
    ..oracle::ANEP_VIZIER_OF_HAZORET
};
