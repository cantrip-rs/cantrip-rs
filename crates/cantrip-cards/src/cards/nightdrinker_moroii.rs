use cantrip_api::*;
use cantrip_mechanics::{disguise, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::you_lose_life::<3>, "When this creature enters, you lose 3 life.")],
    ways: &[disguise::way(Cost::mana(mana("{B}{B}")), "Disguise {B}{B}")],
    ..oracle::NIGHTDRINKER_MOROII
};
