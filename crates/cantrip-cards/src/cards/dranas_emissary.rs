use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::each_opponent_loses_1_life_you_gain_1,
        "At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::DRANAS_EMISSARY
};
