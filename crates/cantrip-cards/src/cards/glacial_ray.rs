use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    splice: Some(Splice::onto_arcane(cost("{1}{R}"))),
    ..oracle::GLACIAL_RAY
};
