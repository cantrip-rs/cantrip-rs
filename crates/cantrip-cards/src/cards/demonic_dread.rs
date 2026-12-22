use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature can't block this turn." Cascade is the keyword's own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[targets::CREATURE], effects::first_target_cant_block_this_turn),
    ..oracle::DEMONIC_DREAD
};
