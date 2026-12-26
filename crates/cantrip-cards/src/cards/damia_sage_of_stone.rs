use cantrip_api::*;
use cantrip_mechanics::{effects, fewer_than_cards_in_hand, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::draw_up_to_cards_in_hand::<7>,
        "At the beginning of your upkeep, if you have fewer than seven cards in hand, draw cards equal to the difference.",
    )
    .condition(fewer_than_cards_in_hand::<7>)],
    ..oracle::DAMIA_SAGE_OF_STONE
};
