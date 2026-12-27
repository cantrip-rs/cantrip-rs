use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, proliferate." (CR 603.10a, 701.34a): the trigger looks back at the creature as it last was, and the
/// proliferate is a choice of any number, including none.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::proliferate, "When this creature dies, proliferate.")],
    ..oracle::MARTYR_FOR_THE_CAUSE
};
