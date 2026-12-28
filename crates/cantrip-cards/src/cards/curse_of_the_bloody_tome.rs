use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        effects::that_player_mills::<2>,
        "At the beginning of enchanted player's upkeep, that player mills two cards.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THE_BLOODY_TOME
};
