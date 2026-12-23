use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Momo enters, he deals 4 damage to target tapped creature an opponent controls" (CR 603.6a, 120.3): the target is
/// chosen as the trigger goes on the stack, and the 4 is dealt to it if it is still a tapped creature an opponent controls.
// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::damage_first_target::<4>, "When Momo enters, he deals 4 damage to target tapped creature an opponent controls.")
        .targets(&[targets::TAPPED_CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::MOMO_RAMBUNCTIOUS_RASCAL
};
