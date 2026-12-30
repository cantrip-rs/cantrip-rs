use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counter_on_each_target,
            "When this artifact enters, put a +1/+1 counter on each of up to four target creatures.",
        )
        .targets(&[targets::CREATURE.between(0, 4)]),
        ability(
            cost("{2}, {T}").and(sacrifice(1, targets::token_you_control)),
            double::each_kind_of_counter_on_each_target,
            "{2}, {T}, Sacrifice a token: Double the number of each kind of counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ARCADE_CABINET
};
