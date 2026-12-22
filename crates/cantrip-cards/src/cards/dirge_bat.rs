use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{4}{B}{B}"), "Mutate {4}{B}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::destroy_first_target, "Whenever this creature mutates, destroy target creature or planeswalker an opponent controls.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS])],
    ..oracle::DIRGE_BAT
};
