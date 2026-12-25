use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_SECOND_SPELL,
        |g, item| library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 3),
        "Whenever you cast your second spell each turn, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.",
    )],
    ..oracle::FIRJA_JUDGE_OF_VALOR
};
