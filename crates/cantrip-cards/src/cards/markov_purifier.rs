use cantrip_api::*;
use cantrip_mechanics::history::you_gained_life_this_turn;
use cantrip_mechanics::{effects, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your end step, if you gained life this turn, you may pay {2}. If you do, draw a card." (CR 118.12, 121.1)
        triggered(
            YOUR_END_STEP,
            |g, item| effects::may_pay_to_draw(g, item, cost("{2}")),
            "At the beginning of your end step, if you gained life this turn, you may pay {2}. If you do, draw a card.",
        )
        .condition(you_gained_life_this_turn),
    ],
    ..oracle::MARKOV_PURIFIER
};
