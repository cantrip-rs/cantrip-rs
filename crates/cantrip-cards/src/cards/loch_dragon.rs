use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_ATTACKS,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever this creature enters or attacks, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::LOCH_DRAGON
};
