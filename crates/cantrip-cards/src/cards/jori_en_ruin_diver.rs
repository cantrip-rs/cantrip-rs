use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever you cast your second spell each turn, draw a card." (CR 603.2, 121.1): the second spell cast by the controller
    // this turn, counted by the game's history of casts.
    abilities: &[triggered(triggers::YOU_CAST_YOUR_SECOND_SPELL, effects::draw_a_card, "Whenever you cast your second spell each turn, draw a card.")],
    ..oracle::JORI_EN_RUIN_DIVER
};
