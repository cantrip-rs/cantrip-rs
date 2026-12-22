use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}"), effects::this_gets::<3, 3>, "{T}: This creature gets +3/+3 until end of turn.")],
    ..oracle::BOA_CONSTRICTOR
};
