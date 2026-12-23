use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, counter target spell." (CR 603.6a, 701.6a): the spell is chosen as the trigger goes on the stack, and
/// countered as it resolves only while it is still a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::counter_first_target, "When this creature enters, counter target spell.").targets(&[targets::SPELL])],
    ..oracle::MYSTIC_SNAKE
};
