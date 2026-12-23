use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::each_player_draws_a_card, "When this creature enters, each player draws a card.")],
    ..oracle::SOARING_SHOW_OFF
};
