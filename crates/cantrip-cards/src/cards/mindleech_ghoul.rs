use cantrip_api::*;
use cantrip_mechanics::{each_opponent_exiles_a_card_from_hand, exploit};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            |g, item| each_opponent_exiles_a_card_from_hand(g, item.controller, item.object).map(|_| ()),
            "When this creature exploits a creature, each opponent exiles a card from their hand.",
        ),
    ],
    ..oracle::MINDLEECH_GHOUL
};
