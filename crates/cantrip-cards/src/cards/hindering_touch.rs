use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {2}" (CR 118.12a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays::<2>),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::HINDERING_TOUCH
};
