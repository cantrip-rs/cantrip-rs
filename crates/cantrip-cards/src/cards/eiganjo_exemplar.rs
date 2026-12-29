use cantrip_api::*;
use cantrip_mechanics::triggers::{self, SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        triggers::subject_gets::<1, 1>,
        "Whenever a Samurai or Warrior you control attacks alone, it gets +1/+1 until end of turn.",
    )],
    ..oracle::EIGANJO_EXEMPLAR
};
