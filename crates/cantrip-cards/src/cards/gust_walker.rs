use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::this_gets_and_gains_flying::<1, 1>,
        "You may exert this creature as it attacks. When you do, it gets +1/+1 and gains flying until end of turn.",
    )],
    ..oracle::GUST_WALKER
};
