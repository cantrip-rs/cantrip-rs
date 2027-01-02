use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{commander, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::draw_a_card,
        "Lieutenant \u{2014} At the beginning of combat on your turn, if you control your commander, draw a card.",
    )
    // The lieutenant's intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
    .condition(commander::you_control_your_commander)],
    ..oracle::LOYAL_DRAKE
};
