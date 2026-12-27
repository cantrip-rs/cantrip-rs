use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, proliferate." (CR 701.34a): the controller chooses any number of permanents and players with a
/// counter, and each chosen one gets another counter of each kind already there. Choosing none is legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::proliferate, "When this creature enters, proliferate.")],
    ..oracle::BLOOM_HULK
};
