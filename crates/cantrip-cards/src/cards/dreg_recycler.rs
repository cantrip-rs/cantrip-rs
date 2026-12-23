use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(Cost::sacrifice(1, filters::artifact_or_creature)),
        effects::each_opponent_loses_1_life_you_gain_1,
        "{T}, Sacrifice an artifact or creature: Each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::DREG_RECYCLER
};
