use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{G}"), "Mutate {3}{G}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::two_plus_one_counters_on_this, "Whenever this creature mutates, put two +1/+1 counters on it.")],
    ..oracle::GLOWSTONE_RECLUSE
};
