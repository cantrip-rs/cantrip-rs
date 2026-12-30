use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::you_lose_life::<1>,
        "At the beginning of your end step, you lose 1 life.",
    )],
    ..oracle::UNHOLY_FIEND
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::may_transform_this,
        "At the beginning of your upkeep, you may transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::CLOISTERED_YOUTH
};
