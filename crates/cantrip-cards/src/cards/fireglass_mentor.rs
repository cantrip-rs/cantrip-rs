use cantrip_api::*;
use cantrip_mechanics::{history::an_opponent_lost_life, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_SECOND_MAIN_PHASE,
        library::exile_top_choose_one_play_this_turn::<2>,
        "At the beginning of your second main phase, if an opponent lost life this turn, exile the top two cards of your library. Choose one of them. Until end of turn, you may play that card.",
    )
    .condition(an_opponent_lost_life)],
    ..oracle::FIREGLASS_MENTOR
};
