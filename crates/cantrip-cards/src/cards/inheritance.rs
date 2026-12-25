use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_DIES};
use cantrip_oracle as oracle;

/// "Whenever a creature dies, you may pay {3}. If you do, draw a card" (CR 700.4, 603.10a, 121.1): any creature, yours or not,
/// whose death is seen as it last was on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_DIES,
        |g, item| effects::may_pay_to_draw(g, item, cost("{3}")),
        "Whenever a creature dies, you may pay {3}. If you do, draw a card.",
    )],
    ..oracle::INHERITANCE
};
