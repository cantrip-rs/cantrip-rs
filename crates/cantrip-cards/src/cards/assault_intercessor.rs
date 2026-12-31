use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_AN_OPPONENT_CONTROLS_DIES,
        effects::that_player_loses_life::<2>,
        "Chainsword \u{2014} Whenever a creature an opponent controls dies, that player loses 2 life.",
    )],
    ..oracle::ASSAULT_INTERCESSOR
};
