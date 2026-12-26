use cantrip_api::*;
use cantrip_mechanics::{behold, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, behold::goblin), regenerate::this_effect, "Sacrifice a Goblin: Regenerate this creature.")],
    ..oracle::GOBLIN_TURNCOAT
};
