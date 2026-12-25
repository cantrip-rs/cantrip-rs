use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped" (CR 603.2, 701.26a): tapping for a cost, for a mana ability, or by an attack all count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        effects::first_target_cant_block_this_turn,
        "Whenever this creature becomes tapped, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::RENEGADE_WHEELSMITH
};
