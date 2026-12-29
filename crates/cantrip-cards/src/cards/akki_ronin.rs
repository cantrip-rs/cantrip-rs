use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever a Samurai or Warrior you control attacks alone, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::AKKI_RONIN
};
