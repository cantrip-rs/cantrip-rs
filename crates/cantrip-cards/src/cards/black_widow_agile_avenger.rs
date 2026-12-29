use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Menace is a core keyword. "Whenever an opponent draws their second card each turn" (CR 121.2, 603.2): each opponent has a
/// second card of their own.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DRAWS_THEIR_SECOND_CARD,
        effects::plus_one_counter_on_this_and_draw_a_card,
        "Whenever an opponent draws their second card each turn, put a +1/+1 counter on Black Widow and you draw a card.",
    )],
    ..oracle::BLACK_WIDOW_AGILE_AVENGER
};
