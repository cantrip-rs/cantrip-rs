use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_leaves),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever a token you control leaves the battlefield, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::NADIERS_NIGHTBLADE
};
