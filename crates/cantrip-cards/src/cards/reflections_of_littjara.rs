use cantrip_api::*;
use cantrip_mechanics::{chosen_type, copy};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, chosen_type::you_cast_chosen_type),
        copy::copy_that_spell,
        "Whenever you cast a spell of the chosen type, copy that spell. (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::REFLECTIONS_OF_LITTJARA
};
