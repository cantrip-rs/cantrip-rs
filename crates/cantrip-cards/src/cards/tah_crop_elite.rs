use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::creatures_you_control_get::<1, 1>,
        "You may exert this creature as it attacks. When you do, creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::TAH_CROP_ELITE
};
