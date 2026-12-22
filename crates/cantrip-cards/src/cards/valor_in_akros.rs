use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, creatures you control get +1/+1 until end of turn." A triggered ability (CR 603.1) whose
/// trigger fires for any creature under its controller's control as it enters, the entering creature included. The pump is until
/// end of turn on the creatures the controller controls as it resolves (CR 611.2), so a creature entering later is not pumped by an
/// earlier trigger. Purphoros, God of the Forge uses the same enters trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        effects::creatures_you_control_get::<1, 1>,
        "Whenever a creature you control enters, creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::VALOR_IN_AKROS
};
