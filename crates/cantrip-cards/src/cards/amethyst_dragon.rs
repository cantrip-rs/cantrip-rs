use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static EXPLOSIVE_CRYSTAL_CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 4, reads: None }),
    ..oracle::EXPLOSIVE_CRYSTAL
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&EXPLOSIVE_CRYSTAL_CARD),
    ..oracle::AMETHYST_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&EXPLOSIVE_CRYSTAL_CARD];
