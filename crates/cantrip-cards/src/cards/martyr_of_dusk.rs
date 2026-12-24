use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_vampire_lifelink,
        "When this creature dies, create a 1/1 white Vampire creature token with lifelink.",
    )],
    ..oracle::MARTYR_OF_DUSK
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
