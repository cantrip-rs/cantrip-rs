use cantrip_api::*;
use cantrip_mechanics::{players, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        players::each_other_player_may_draw_up_to::<3>,
        "When this creature enters, each other player may draw up to three cards.",
    )],
    ..oracle::INDENTURED_DJINN
};
