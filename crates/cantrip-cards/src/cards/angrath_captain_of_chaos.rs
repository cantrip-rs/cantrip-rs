use cantrip_api::*;
use cantrip_mechanics::{amass, statics, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_menace, "Creatures you control have menace.")],
    abilities: &[ability(loyalty(-2), amass::amass_zombies::<2>, "\u{2212}2: Amass Zombies 2.")],
    ..oracle::ANGRATH_CAPTAIN_OF_CHAOS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];
