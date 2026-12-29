use cantrip_api::*;
use cantrip_mechanics::{storm, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Squirrel creature token" (CR 111.1). Storm (CR 702.40a) copies it for each spell cast before it this turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_squirrel),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::CHATTERSTORM
};
