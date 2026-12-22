use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 2)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 2, reads: None }),
    ..oracle::TWIN_BOLT
};
