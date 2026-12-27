use cantrip_api::*;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        library::exile_top_two_cards_play_until_end_of_next_turn,
        "Exile the top two cards of your library. Until the end of your next turn, you may play those cards.",
    ),
    mode(tokens::create_three_treasures, "Create three Treasure tokens."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_DIES,
        &MODAL,
        "When Atsushi dies, choose one \u{2014}\n\u{2022} Exile the top two cards of your library. Until the end of your next turn, you may play those cards.\n\u{2022} Create three Treasure tokens.",
    )],
    ..oracle::ATSUSHI_THE_BLAZING_SKY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
