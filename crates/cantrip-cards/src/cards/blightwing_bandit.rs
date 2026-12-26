use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        library::exile_that_players_top_card_face_down_may_play_it,
        "Whenever you cast your first spell during each opponent's turn, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast it.",
    )],
    ..oracle::BLIGHTWING_BANDIT
};
