use cantrip_api::*;
use cantrip_mechanics::triggers::{subject_gets, CREATURE_YOU_CONTROL_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(CREATURE_YOU_CONTROL_ATTACKS, subject_gets::<2, 2>, "Whenever a creature you control attacks, it gets +2/+2 until end of turn.")],
    ..oracle::FERVENT_CHARGE
};
