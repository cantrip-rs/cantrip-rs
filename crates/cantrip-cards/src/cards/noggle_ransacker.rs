use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::each_player_draws_then_discards_at_random::<2, 1>,
        "When this creature enters, each player draws two cards, then discards a card at random.",
    )],
    ..oracle::NOGGLE_RANSACKER
};
