use cantrip_api::*;
use cantrip_mechanics::{affinity, clockwork, delayed};
use cantrip_oracle as oracle;

const TEXT: &str = "When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)";

/// The delayed ability of end of combat (CR 603.7a) returns the creature the attack or block triggered for, and leaves one that is no
/// longer on the battlefield where it is (the parenthetical, `delayed::return_subject_to_hand`).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[clockwork::attacks_or_blocks(TEXT)],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, TEXT)],
    ..oracle::QUICKSILVER_BEHEMOTH
};
