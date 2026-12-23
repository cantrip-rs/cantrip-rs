use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control dies, scry 1" (CR 701.22a, 603.10a, 700.4): itself included, as it
/// last was on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::scry_one,
        "Whenever this creature or another creature you control dies, scry 1.",
    )],
    ..oracle::WARTEYE_WITCH
};
