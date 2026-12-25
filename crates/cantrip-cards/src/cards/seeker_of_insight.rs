use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::loot, "{T}: Draw a card, then discard a card. Activate only if you've cast a noncreature spell this turn.")
        .condition(history::you_cast_a_noncreature_spell_this_turn)],
    ..oracle::SEEKER_OF_INSIGHT
};
