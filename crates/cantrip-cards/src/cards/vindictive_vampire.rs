use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
        |g, item| effects::damage_each_opponent_and_gain_life(g, item, 1),
        "Whenever another creature you control dies, this creature deals 1 damage to each opponent and you gain 1 life.",
    )],
    ..oracle::VINDICTIVE_VAMPIRE
};
