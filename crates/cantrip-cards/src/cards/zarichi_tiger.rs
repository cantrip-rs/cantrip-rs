use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}").and(TAP), effects::gain_life_amount::<2>, "{1}{W}, {T}: You gain 2 life.")],
    ..oracle::ZARICHI_TIGER
};
