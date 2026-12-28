use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 black Zombie enchantment creature token?", "", "Pay {cost}", "Don't pay");

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ENCHANTMENT];

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature
/// token" (CR 603.2, 118.12, 111.4). Intimidate is the core keyword, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        |g, item| tokens::may_pay_to_create(g, item, cost("{2}{B}"), &PAY, &tokens::ZOMBIE_ENCHANTMENT, 1),
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature token.",
    )],
    ..oracle::FORLORN_PSEUDAMMA
};
