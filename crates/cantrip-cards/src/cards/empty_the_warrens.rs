use cantrip_api::*;
use cantrip_mechanics::storm;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_goblins::<2>),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::EMPTY_THE_WARRENS
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
