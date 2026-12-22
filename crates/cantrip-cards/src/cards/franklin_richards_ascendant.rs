use cantrip_api::*;
use cantrip_mechanics::{discover, triggers};
use cantrip_oracle as oracle;

/// "If you've cast a noncreature spell this turn" (CR 601.2a, 603.4): a noncreature spell this player cast this turn, as it
/// was cast (`Cast::types`), of whether or not it resolved. A creature spell does not count.
fn you_cast_a_noncreature_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).any(|c| !c.types.has(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        discover::discover_n::<6>,
        "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, discover 6.",
    )
    .condition(you_cast_a_noncreature_spell_this_turn)],
    ..oracle::FRANKLIN_RICHARDS_ASCENDANT
};
