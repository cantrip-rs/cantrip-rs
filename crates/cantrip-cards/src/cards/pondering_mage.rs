use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::look_at_top_three_then_draw,
        "When this creature enters, look at the top three cards of your library, then put them back in any order. You may shuffle. Draw a card.",
    )],
    ..oracle::PONDERING_MAGE
};
