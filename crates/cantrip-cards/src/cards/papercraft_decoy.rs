use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may pay {2}. If you do, draw a card." (CR 118.12, 608.2d): the controller chooses whether to pay as it resolves.
    abilities: &[triggered(
        THIS_LEAVES,
        |g, item| effects::may_pay_to_draw(g, item, cost("{2}")),
        "When this creature leaves the battlefield, you may pay {2}. If you do, draw a card.",
    )],
    ..oracle::PAPERCRAFT_DECOY
};
