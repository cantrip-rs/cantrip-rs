use cantrip_api::*;
use cantrip_mechanics::{effects, storm};
use cantrip_oracle as oracle;

/// "Proliferate" (CR 701.34a). Storm (CR 702.40a) copies it for each spell cast before it this turn, and each copy proliferates by itself.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::proliferate),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::RADSTORM
};
