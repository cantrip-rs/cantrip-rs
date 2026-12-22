use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::this_gets_and_gains_first_strike::<1, 0>,
        "You may exert this creature as it attacks. When you do, it gets +1/+0 and gains first strike until end of turn.",
    )],
    ..oracle::RHET_CROP_SPEARMASTER
};
