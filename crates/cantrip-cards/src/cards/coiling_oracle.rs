use cantrip_api::*;
use cantrip_mechanics::{library::reveal_top_land_onto_battlefield_else_hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, reveal_top_land_onto_battlefield_else_hand, "When this creature enters, reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put that card into your hand.")],
    ..oracle::COILING_ORACLE
};
