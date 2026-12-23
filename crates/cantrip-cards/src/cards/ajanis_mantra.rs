use cantrip_api::*;
use cantrip_mechanics::{effects::may_gain_1_life, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, may_gain_1_life, "At the beginning of your upkeep, you may gain 1 life.")],
    ..oracle::AJANIS_MANTRA
};
