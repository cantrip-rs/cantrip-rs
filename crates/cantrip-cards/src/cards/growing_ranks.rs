use cantrip_api::*;
use cantrip_mechanics::{populate, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, populate::populate, "At the beginning of your upkeep, populate.")],
    ..oracle::GROWING_RANKS
};
