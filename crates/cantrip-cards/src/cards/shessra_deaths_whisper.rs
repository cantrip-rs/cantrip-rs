use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_END_STEP};
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::target_creature_blocks_this_turn_if_able,
            "Bewitching Whispers — When Shessra enters, target creature blocks this turn if able.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            YOUR_END_STEP,
            |g, item| effects::may_pay_to_draw(g, item, life(2)),
            "Whispers of the Grave — At the beginning of your end step, if a creature died this turn, you may pay 2 life. If you do, draw a card.",
        )
        .condition(history::a_creature_died_this_turn),
    ],
    ..oracle::SHESSRA_DEATHS_WHISPER
};
