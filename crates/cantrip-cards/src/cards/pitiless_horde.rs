use cantrip_api::*;
use cantrip_mechanics::{dash, effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, effects::you_lose_life::<2>, "At the beginning of your upkeep, you lose 2 life.")],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{2}{B}{B}"), "Dash {2}{B}{B}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::PITILESS_HORDE
};
