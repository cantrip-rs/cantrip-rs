use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        THIS_ATTACKS,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever this creature attacks, you may discard a card. If you do, draw a card.",
    ),
    ],
    ..oracle::BURNING_TREE_VANDAL
};
