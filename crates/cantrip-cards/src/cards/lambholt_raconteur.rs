use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// The nightbound face: "Whenever you cast a noncreature spell, this creature deals 2 damage to each opponent." Nightbound is the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        effects::damage_each_opponent_n::<2>,
        "Whenever you cast a noncreature spell, this creature deals 2 damage to each opponent.",
    )],
    ..oracle::LAMBHOLT_RAVAGER
};

/// The daybound face: "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent." Daybound is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        effects::damage_each_opponent_n::<1>,
        "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.",
    )],
    back: Some(&BACK),
    ..oracle::LAMBHOLT_RACONTEUR
};
