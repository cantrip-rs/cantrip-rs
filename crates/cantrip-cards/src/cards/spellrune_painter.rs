use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The nightbound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::this_gets::<2, 2>,
        "Whenever you cast an instant or sorcery spell, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::SPELLRUNE_HOWLER
};

/// The daybound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::this_gets::<1, 1>,
        "Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.",
    )],
    back: Some(&BACK),
    ..oracle::SPELLRUNE_PAINTER
};
