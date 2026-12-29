use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::this_gets::<0, 3>, "{W}, {T}: This creature gets +0/+3 until end of turn.")],
    ..oracle::ABBEY_MATRON
};
