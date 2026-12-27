use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, proliferate." (CR 603.6a, 701.34a): the trigger goes on the stack once when the Dambreaker enters, and the
/// proliferate is a choice of any number, including none.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::proliferate, "When this creature enters, proliferate.")],
    ..oracle::KIORAS_DAMBREAKER
};
