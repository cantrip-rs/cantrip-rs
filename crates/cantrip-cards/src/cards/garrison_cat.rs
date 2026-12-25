use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_human_soldiers::<1>,
        "When this creature dies, create a 1/1 white Human Soldier creature token.",
    )],
    ..oracle::GARRISON_CAT
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
