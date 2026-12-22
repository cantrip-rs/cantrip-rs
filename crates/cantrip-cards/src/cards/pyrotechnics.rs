use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ANY.between(0, TargetSpec::ANY_NUMBER)],
        effects::damage_divided_among_targets,
    ),
    divide: Some(Divide { total: 4, reads: None }),
    ..oracle::PYROTECHNICS
};
