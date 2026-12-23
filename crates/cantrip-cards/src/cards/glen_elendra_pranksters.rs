use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell during an opponent's turn, you may return target creature you control to its owner's hand." (CR 603.2,
/// 603.5): the spell's cast is the event, so a spell cast on the opponent's turn with the Pranksters already out. The target is
/// a creature its controller controls (the Pranksters themselves included), chosen as the trigger goes on the stack; the "may" is
/// asked as it resolves, and declining leaves the creature where it is (CR 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        effects::may_return_first_target_to_hand,
        "Whenever you cast a spell during an opponent's turn, you may return target creature you control to its owner's hand.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::GLEN_ELENDRA_PRANKSTERS
};
