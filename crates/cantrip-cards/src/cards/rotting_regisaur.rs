use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, effects::discard_a_card, "At the beginning of your upkeep, discard a card.")],
    ..oracle::ROTTING_REGISAUR
};
