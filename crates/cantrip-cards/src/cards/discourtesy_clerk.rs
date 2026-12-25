use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION,
        triggered(
            triggers::YOUR_END_STEP,
            effects::draw_a_card_and_lose_1_life,
            "At the beginning of your end step, if you control three or more Attractions, you draw a card and you lose 1 life.",
        )
        .condition(attractions::you_control_three_or_more),
    ],
    ..oracle::DISCOURTESY_CLERK
};
