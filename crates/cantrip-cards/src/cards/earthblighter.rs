use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP).and(sacrifice(1, behold::goblin)),
        effects::destroy_first_target,
        "{2}{B}, {T}, Sacrifice a Goblin: Destroy target land.",
    )
    .targets(&[targets::LAND])],
    ..oracle::EARTHBLIGHTER
};
