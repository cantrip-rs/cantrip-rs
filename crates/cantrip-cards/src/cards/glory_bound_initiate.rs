use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::this_gets_and_gains_lifelink::<1, 3>,
        "You may exert this creature as it attacks. When you do, it gets +1/+3 and gains lifelink until end of turn.",
    )],
    ..oracle::GLORY_BOUND_INITIATE
};
