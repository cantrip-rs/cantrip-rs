use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tokens::create_a_vampire_lifelink,
        "When this creature enters, create a 1/1 white Vampire creature token with lifelink.",
    )],
    ..oracle::PALADIN_OF_THE_BLOODSTAINED
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
