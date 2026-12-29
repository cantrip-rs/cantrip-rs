use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control enters, creatures you control get +1/+1 until end of turn." (CR 603.6a, 611.2c):
/// the creatures you control as the ability resolves, this one and the one that entered among them.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::creatures_you_control_get::<1, 1>,
        "Whenever another creature you control enters, creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::GOLDNIGHT_COMMANDER
};
