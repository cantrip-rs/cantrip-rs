use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_discards_a_card_at_random,
        "At the beginning of each player's upkeep, that player discards a card at random.",
    )],
    ..oracle::BOTTOMLESS_PIT
};
