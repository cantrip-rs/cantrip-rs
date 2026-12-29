use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card" (CR 119.3, 121.1): this creature may be the one sacrificed.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(sacrifice(1, targets::filters::creature_or_planeswalker)),
        effects::gain_life_then_draw::<1, 1>,
        "{3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card.",
    )],
    ..oracle::SPARK_REAPER
};
