use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{4}{B}"), "Mutate {4}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::each_opponent_sacrifices_creatures::<1>, "Whenever this creature mutates, each opponent sacrifices a creature of their choice.")],
    ..oracle::CHITTERING_HARVESTER
};
