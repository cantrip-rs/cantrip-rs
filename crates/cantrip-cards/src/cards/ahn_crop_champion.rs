use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::untap_other_creatures_you_control,
        "You may exert this creature as it attacks. When you do, untap all other creatures you control.",
    )],
    ..oracle::AHN_CROP_CHAMPION
};
