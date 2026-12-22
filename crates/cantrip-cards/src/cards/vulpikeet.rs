use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{W}"), "Mutate {2}{W}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::plus_one_counter_on_this, "Whenever this creature mutates, put a +1/+1 counter on it.")],
    ..oracle::VULPIKEET
};
