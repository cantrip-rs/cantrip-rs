use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Destroy target land." (CR 701.8a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::VOLCANIC_AWAKENING
};
