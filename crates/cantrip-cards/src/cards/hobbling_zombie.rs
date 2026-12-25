use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_a_decayed_zombie,
        "When this creature dies, create a 2/2 black Zombie creature token with decayed.",
    )],
    ..oracle::HOBBLING_ZOMBIE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
