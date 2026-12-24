use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_soldier_with_lifelink,
        "When this creature dies, create a 1/1 white Soldier creature token with lifelink.",
    )],
    ..oracle::HUNTED_WITNESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
