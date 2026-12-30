use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::may_transform_this,
        "Whenever another creature you control dies, you may transform this creature.",
    )],
    ..oracle::THRABEN_SENTRY
};
