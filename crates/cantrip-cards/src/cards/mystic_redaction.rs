use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::scry_one, "At the beginning of your upkeep, scry 1."),
        triggered(triggers::YOU_DISCARD, effects::each_opponent_mills::<2>, "Whenever you discard a card, each opponent mills two cards."),
    ],
    ..oracle::MYSTIC_REDACTION
};
