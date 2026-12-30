use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_TAPPED,
        tokens::create_a_soldier_with_lifelink,
        "Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with lifelink.",
    )],
    ..oracle::EMMARA_SOUL_OF_THE_ACCORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
