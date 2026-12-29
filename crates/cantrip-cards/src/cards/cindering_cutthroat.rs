use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(history::enters_with_a_plus_one_counter_if_an_opponent_lost_life),
    abilities: &[ability(
        cost("{1}{B/R}"),
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Menace),
        "{1}{B/R}: This creature gains menace until end of turn.",
    )],
    ..oracle::CINDERING_CUTTHROAT
};
