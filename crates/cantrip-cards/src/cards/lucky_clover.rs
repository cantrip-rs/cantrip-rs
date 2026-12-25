use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// Only an instant or sorcery is ever an Adventure spell (CR 716.3b), so the shared trigger says it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ADVENTURE_SPELL_YOU_CAST,
        copy::copy_the_cast_spell,
        "Whenever you cast an Adventure instant or sorcery spell, copy it. You may choose new targets for the copy.",
    )],
    ..oracle::LUCKY_CLOVER
};
