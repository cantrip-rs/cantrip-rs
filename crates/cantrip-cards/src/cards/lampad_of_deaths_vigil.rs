use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(Cost::sacrifice(1, filters::creature)),
        effects::each_opponent_loses_1_life_you_gain_1,
        "{1}, Sacrifice a creature: Each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::LAMPAD_OF_DEATHS_VIGIL
};
