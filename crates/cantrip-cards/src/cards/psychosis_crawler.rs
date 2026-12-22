use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_A_CARD,
        effects::each_opponent_loses_1_life,
        "Whenever you draw a card, each opponent loses 1 life.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Psychosis Crawler's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    ..oracle::PSYCHOSIS_CRAWLER
};
