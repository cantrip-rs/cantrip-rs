use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{U}"), "Mutate {3}{U}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::may_return_first_target_to_hand, "Whenever this creature mutates, you may return target creature an opponent controls to its owner's hand.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::POUNCING_SHORESHARK
};
