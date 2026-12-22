use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        tokens::create_a_soldier_artifact,
        "Whenever you cast a noncreature spell, create a 1/1 colorless Soldier artifact creature token.",
    )],
    ..oracle::THIRD_PATH_ICONOCLAST
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
