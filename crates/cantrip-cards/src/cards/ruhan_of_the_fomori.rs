use cantrip_api::*;
use cantrip_mechanics::{combat, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        combat::attack_a_random_opponent_this_combat,
        "At the beginning of combat on your turn, choose an opponent at random. Ruhan attacks that player this combat if able.",
    )],
    ..oracle::RUHAN_OF_THE_FOMORI
};
