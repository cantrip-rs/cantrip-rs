use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create two 1/1 white Soldier enchantment creature tokens?", "", "Pay {cost}", "Don't pay");

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ENCHANTMENT];

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature
/// tokens" (CR 603.2, 118.12, 111.4): both tokens come from the one payment.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| tokens::may_pay_to_create(g, item, cost("{2}{W}"), &PAY, &tokens::SOLDIER_ENCHANTMENT, 2),
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature tokens.",
    )],
    ..oracle::GOD_FAVORED_GENERAL
};
