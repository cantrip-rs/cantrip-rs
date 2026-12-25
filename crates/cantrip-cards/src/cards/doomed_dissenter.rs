use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_zombies::<1>,
        "When this creature dies, create a 2/2 black Zombie creature token.",
    )],
    ..oracle::DOOMED_DISSENTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
