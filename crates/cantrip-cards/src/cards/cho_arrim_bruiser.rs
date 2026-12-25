use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may tap up to two target creatures." (CR 603.5, 701.26a, 115.1): up to two targets, one
/// creature each, chosen as the ability goes on the stack; none chosen is allowed. The "may" is asked as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::you_may_tap_targets, "Whenever this creature attacks, you may tap up to two target creatures.")
        .targets(&[targets::CREATURE.between(0, 2)])],
    ..oracle::CHO_ARRIM_BRUISER
};
