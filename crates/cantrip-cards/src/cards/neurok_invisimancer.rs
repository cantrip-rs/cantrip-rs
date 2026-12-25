use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature can't be blocked." is the CantBeBlocked keyword (CR 509.1b), read from the JSON. The enter trigger is "When this
/// creature enters, target creature can't be blocked this turn" (CR 603.1, 509.1b): the target is chosen as the trigger goes on the
/// stack (CR 603.3d), and the restriction ends in the cleanup step (CR 514.2). Amphin Pathmage and Wormhole Serpent print the same
/// effect on their own abilities.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_cant_be_blocked_this_turn,
        "When this creature enters, target creature can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NEUROK_INVISIMANCER
};
