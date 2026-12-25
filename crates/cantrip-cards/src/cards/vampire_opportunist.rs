use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}{B}"), effects::each_opponent_loses_life_you_gain_life::<2>, "{6}{B}: Each opponent loses 2 life and you gain 2 life.")],
    ..oracle::VAMPIRE_OPPORTUNIST
};
