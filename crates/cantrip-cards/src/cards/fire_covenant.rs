use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: None }),
    // As an additional cost to cast this spell, pay X life.
    additional_cost: Some(cantrip_api::pay_x_life()),
    ..oracle::FIRE_COVENANT
};
