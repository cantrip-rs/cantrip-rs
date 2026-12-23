use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, exile target permanent" (CR 701.13a, 603.10a): the creature is in the graveyard when the trigger
/// is put on the stack, so it can never be its own target; any permanent may be chosen.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::exile_first_target, "When this creature dies, exile target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::ARCHON_OF_JUSTICE
};
