use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOU_GAIN_LIFE, effects::each_opponent_loses_1_life, "Whenever you gain life, each opponent loses 1 life."),
        ability(
            cost("{1}").and(sacrifice(1, filters::another_creature)),
            effects::this_gets_plus_x_plus_0_for_the_cost_creatures_power,
            "{1}, Sacrifice another creature: Dina gets +X/+0 until end of turn, where X is the sacrificed creature's power.",
        ),
    ],
    ..oracle::DINA_SOUL_STEEPER
};
