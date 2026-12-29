use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::you_mill::<1>, "{1}, {T}: Mill a card.")],
    ..oracle::EXCAVATED_WALL
};
