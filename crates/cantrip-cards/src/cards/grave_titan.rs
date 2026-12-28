use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        tokens::create_zombies::<2>,
        "Whenever this creature enters or attacks, create two 2/2 black Zombie creature tokens.",
    )],
    ..oracle::GRAVE_TITAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
