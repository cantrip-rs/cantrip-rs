use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, proliferate." (CR 603.10a, 701.34a): the Rat's trigger looks back at it as it last was, and the proliferate
/// is a choice of any number, including none.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::proliferate, "When this creature dies, proliferate.")],
    ..oracle::BLIGHTBELLY_RAT
};
