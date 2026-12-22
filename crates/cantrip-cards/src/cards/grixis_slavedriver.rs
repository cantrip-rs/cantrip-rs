use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_LEAVES, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_LEAVES, tokens::create_zombies::<1>, "When this creature leaves the battlefield, create a 2/2 black Zombie creature token."),
        unearth::ability(mana("{3}{B}"), "Unearth {3}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::GRIXIS_SLAVEDRIVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
