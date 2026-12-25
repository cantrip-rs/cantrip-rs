use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_gets::<2, 2>,
        "Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +2/+2 until end of turn.",
    )
    .condition(ferocious::you_control_asked)],
    ..oracle::ORNERY_DILOPHOSAUR
};
