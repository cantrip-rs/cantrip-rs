use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), effects::gain_one_life, "{1}, {T}: You gain 1 life.")],
    ..oracle::TANGLEBLOOM
};
