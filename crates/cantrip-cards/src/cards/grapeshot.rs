use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Grapeshot deals 1 damage to any target." (CR 115.4, 120.3): the original and each copy alike. "Storm" (CR 702.40a):
/// the shared keyword trigger, each copy offered a new target (CR 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::GRAPESHOT
};
