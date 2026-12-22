use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        THIS_ENTERS,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "When this creature enters, you may discard a card. If you do, draw a card.",
    ),
    ],
    ..oracle::PLUNDERING_PREDATOR
};
