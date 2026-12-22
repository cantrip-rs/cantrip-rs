use cantrip_api::*;
use cantrip_mechanics::{storm, time_travel::time_travel};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], time_travel),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::ALL_OF_HISTORY_ALL_AT_ONCE
};
