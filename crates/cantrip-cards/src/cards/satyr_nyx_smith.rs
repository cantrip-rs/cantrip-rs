use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 3/1 red Elemental enchantment creature token with haste?", "", "Pay {cost}", "Don't pay");

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_ENCHANTMENT];

/// "Haste" (core keyword, read from the card's JSON). "Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do,
/// create a 3/1 red Elemental enchantment creature token with haste" (CR 603.2, 118.12, 111.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| tokens::may_pay_to_create(g, item, cost("{2}{R}"), &PAY, &tokens::ELEMENTAL_ENCHANTMENT, 1),
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do, create a 3/1 red Elemental enchantment creature token with haste.",
    )],
    ..oracle::SATYR_NYX_SMITH
};
