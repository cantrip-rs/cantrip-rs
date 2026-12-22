use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::gain_one_life, "{W}, {T}: You gain 1 life.")],
    ..oracle::STONE_HAVEN_MEDIC
};
