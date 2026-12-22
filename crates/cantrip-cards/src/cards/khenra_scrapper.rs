use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::this_gets::<2, 0>,
        "You may exert this creature as it attacks. When you do, it gets +2/+0 until end of turn.",
    )],
    ..oracle::KHENRA_SCRAPPER
};
