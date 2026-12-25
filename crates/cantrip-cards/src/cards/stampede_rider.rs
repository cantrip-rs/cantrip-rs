use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        effects::this_gets::<1, 1>,
        "At the beginning of each combat, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn.",
    )
    .condition(ferocious::you_control_asked)],
    ..oracle::STAMPEDE_RIDER
};
