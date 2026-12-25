use cantrip_api::*;
use cantrip_mechanics::{effects, modular};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_WHELP
};
