use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::damage_first_target::<1>,
        "Whenever this creature attacks, it deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::RAGING_REGISAUR
};
