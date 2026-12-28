use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 blue Bird enchantment creature token with flying?", "", "Pay {cost}", "Don't pay");

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD_ENCHANTMENT];

/// "Whenever this creature becomes untapped, you may pay {2}{U}. If you do, create a 2/2 blue Bird enchantment creature token with
/// flying" (CR 603.2, 118.12, 111.4): the trigger waits for the upkeep of the untap step, and the payment is chosen as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| tokens::may_pay_to_create(g, item, cost("{2}{U}"), &PAY, &tokens::BIRD_ENCHANTMENT, 1),
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{U}. If you do, create a 2/2 blue Bird enchantment creature token with flying.",
    )],
    ..oracle::AERIE_WORSHIPPERS
};
