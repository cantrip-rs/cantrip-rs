use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(Cost::sacrifice(1, filters::another_creature)),
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "{T}, Sacrifice another creature: Each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::VERMIN_GORGER
};
