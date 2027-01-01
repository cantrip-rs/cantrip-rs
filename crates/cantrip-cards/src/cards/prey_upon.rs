use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control fights target creature you don't control." (CR 701.14a): each deals damage equal to its power to
/// the other; neither does if either is an illegal target or no longer a creature as it resolves (CR 701.14b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], fight::first_target_fights_second),
    ..oracle::PREY_UPON
};
