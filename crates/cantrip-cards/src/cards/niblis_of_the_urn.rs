use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may tap target creature." (CR 603.5, 701.26a): the target is any creature, chosen as the
/// ability goes on the stack; the "may" is asked as it resolves, and only a yes taps it if it is still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::you_may_tap_targets, "Whenever this creature attacks, you may tap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::NIBLIS_OF_THE_URN
};
