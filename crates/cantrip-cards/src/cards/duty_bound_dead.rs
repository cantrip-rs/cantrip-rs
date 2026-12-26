use cantrip_api::*;
use cantrip_mechanics::{regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(cost("{3}{B}"), regenerate::this_effect, "{3}{B}: Regenerate this creature."),
    ],
    ..oracle::DUTY_BOUND_DEAD
};
