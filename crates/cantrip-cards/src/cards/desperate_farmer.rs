use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES};
use cantrip_oracle as oracle;

/// "When another creature you control dies, transform this creature." (CR 603.2, 701.27a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::transform_self,
        "When another creature you control dies, transform this creature.",
    )],
    ..oracle::DESPERATE_FARMER
};
