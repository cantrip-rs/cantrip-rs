use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand." (CR 400.3, 608.2b). Storm (CR 702.40a) copies it for each spell cast before it
/// this turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::TEMPORAL_FISSURE
};
