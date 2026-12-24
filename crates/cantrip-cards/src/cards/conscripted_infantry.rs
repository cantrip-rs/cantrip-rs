use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_soldier_artifact,
        "When this creature dies, create a 1/1 colorless Soldier artifact creature token.",
    )],
    ..oracle::CONSCRIPTED_INFANTRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
