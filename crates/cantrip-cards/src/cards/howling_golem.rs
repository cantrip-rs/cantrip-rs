use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        effects::each_player_draws_a_card,
        "Whenever this creature attacks or blocks, each player draws a card.",
    )],
    ..oracle::HOWLING_GOLEM
};
