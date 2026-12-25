use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "When this creature dies, you may pay {1}{U}. If you do, draw a card." (CR 118.12, 603.10a, 608.2d)
    abilities: &[triggered(
        THIS_DIES,
        |g, item| effects::may_pay_to_draw(g, item, cost("{1}{U}")),
        "When this creature dies, you may pay {1}{U}. If you do, draw a card.",
    )],
    ..oracle::MERFOLK_SEER
};
