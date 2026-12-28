use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 3/3 green Centaur enchantment creature token?", "", "Pay {cost}", "Don't pay");

pub static EXTRA: &[&CardDef] = &[&tokens::CENTAUR_ENCHANTMENT];

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{G}. If you do, create a 3/3 green Centaur enchantment creature
/// token" (CR 603.2, 118.12, 111.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| tokens::may_pay_to_create(g, item, cost("{2}{G}"), &PAY, &tokens::CENTAUR_ENCHANTMENT, 1),
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{G}. If you do, create a 3/3 green Centaur enchantment creature token.",
    )],
    ..oracle::PHERES_BAND_RAIDERS
};
