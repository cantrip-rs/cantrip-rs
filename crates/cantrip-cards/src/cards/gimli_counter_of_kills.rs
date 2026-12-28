use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// Trample is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        |g, item| effects::damage_that_player(g, item, 1),
        "Whenever a creature an opponent controls dies, Gimli deals 1 damage to that creature's controller.",
    )],
    ..oracle::GIMLI_COUNTER_OF_KILLS
};
