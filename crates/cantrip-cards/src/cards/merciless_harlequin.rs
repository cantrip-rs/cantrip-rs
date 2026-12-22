use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::draw_a_card_and_lose_1_life,
        "When this creature enters, you draw a card and you lose 1 life.",
    )],
    ways: &[freerunning::way(mana("{1}{B}"), "Freerunning {1}{B}")],
    ..oracle::MERCILESS_HARLEQUIN
};
