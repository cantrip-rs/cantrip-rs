use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, you may destroy target nonland permanent." (CR 603.3d, 608.2b, 701.8a): the target is
/// chosen as the trigger goes on the stack; the "may" is asked as it resolves, and only if the target is still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::may_destroy_first_target,
        "Whenever this creature is dealt damage, you may destroy target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::HIGH_PRIEST_OF_PENANCE
};
