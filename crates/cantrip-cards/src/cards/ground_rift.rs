use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Target creature without flying can't block this turn" (CR 509.1a). Storm (CR 702.40a) copies it for each spell cast before it
/// this turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITHOUT_FLYING], effects::first_target_cant_block_this_turn),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::GROUND_RIFT
};
