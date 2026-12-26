use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        combat::creature_deals_to_what_it_attacks,
        "Whenever a creature you control attacks, this creature deals 1 damage to the player or planeswalker it's attacking.",
    )],
    ..oracle::HELLRIDER
};
