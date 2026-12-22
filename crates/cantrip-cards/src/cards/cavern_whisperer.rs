use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{B}"), "Mutate {3}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::each_opponent_discards_a_card, "Whenever this creature mutates, each opponent discards a card.")],
    ..oracle::CAVERN_WHISPERER
};
