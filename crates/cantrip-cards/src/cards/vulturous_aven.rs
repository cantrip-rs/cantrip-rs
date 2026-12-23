use cantrip_api::*;
use cantrip_mechanics::{effects, exploit};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::draw_two_cards_and_lose_2_life,
            "When this creature exploits a creature, you draw two cards and you lose 2 life.",
        ),
    ],
    ..oracle::VULTUROUS_AVEN
};
