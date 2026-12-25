use cantrip_api::*;
use cantrip_mechanics::{gravestorm, tokens};
use cantrip_oracle as oracle;

/// "Investigate." (CR 701.16a.)
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], investigate),
    abilities: &[gravestorm::trigger("Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the battlefield this turn.)")],
    ..oracle::FOLLOW_THE_BODIES
};
