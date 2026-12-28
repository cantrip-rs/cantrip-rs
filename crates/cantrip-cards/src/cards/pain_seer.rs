use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, reveal the top card of your library and put that card into your hand. You lose
/// life equal to that card's mana value" (CR 207.2c, 603.2, 701.20, 119.3): the card goes to hand first, then the life is lost by its
/// mana value (an X or a land has 0 of it; a card with no mana cost has 0).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::reveal_top_card_to_hand_you_lose_life_equal_to_its_mana_value,
        "Inspired \u{2014} Whenever this creature becomes untapped, reveal the top card of your library and put that card into your hand. You lose life equal to that card's mana value.",
    )],
    ..oracle::PAIN_SEER
};
