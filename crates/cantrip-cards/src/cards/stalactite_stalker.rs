use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::plus_one_counter_on_this,
            "At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature.",
        )
        .condition(history::descended_this_turn),
        ability(
            cost("{2}{B}").and(SACRIFICE_THIS),
            effects::target_creature_gets_minus_x_x_for_this_power,
            "{2}{B}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is this creature's power.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::STALACTITE_STALKER
};
