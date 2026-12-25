use cantrip_api::*;
use cantrip_mechanics::{discover, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        discover::discover_n::<6>,
        "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, discover 6.",
    )
    .condition(history::you_cast_a_noncreature_spell_this_turn)],
    ..oracle::FRANKLIN_RICHARDS_ASCENDANT
};
