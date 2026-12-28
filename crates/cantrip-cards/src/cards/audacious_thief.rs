use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::draw_a_card_and_lose_1_life,
        "Whenever this creature attacks, you draw a card and you lose 1 life.",
    )],
    ..oracle::AUDACIOUS_THIEF
};
