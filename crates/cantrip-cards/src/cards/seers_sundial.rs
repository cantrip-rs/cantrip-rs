use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, you may pay {2}. If you do, draw a card." (CR 118.12, 121.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        |g, item| effects::may_pay_to_draw(g, item, cost("{2}")),
        "Landfall \u{2014} Whenever a land you control enters, you may pay {2}. If you do, draw a card.",
    )],
    ..oracle::SEERS_SUNDIAL
};
