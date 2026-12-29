use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, mill seven cards." (CR 503.1, 701.17a): its controller mills seven at each of their upkeeps.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::you_mill::<7>, "At the beginning of your upkeep, mill seven cards.")],
    ..oracle::TOLARIAN_SERPENT
};
