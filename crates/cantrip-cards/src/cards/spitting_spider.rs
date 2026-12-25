use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, filters::land),
        |g, item| effects::damage_each_creature_with_flying(g, item, 1),
        "Sacrifice a land: This creature deals 1 damage to each creature with flying.",
    )],
    ..oracle::SPITTING_SPIDER
};
