use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{W}"), "Mutate {3}{W}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::gain_life_amount::<4>, "Whenever this creature mutates, you gain 4 life.")],
    ..oracle::MAJESTIC_AURICORN
};
