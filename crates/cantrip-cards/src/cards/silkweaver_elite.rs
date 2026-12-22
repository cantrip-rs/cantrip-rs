use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, draw a card."
/// (CR 207.2c, 603.4): the shared revolt condition.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::draw(g, item, 1),
        "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, draw a card.",
    )
    .condition(history::disappear)],
    ..oracle::SILKWEAVER_ELITE
};
