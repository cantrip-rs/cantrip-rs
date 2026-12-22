use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{U}"), "Mutate {3}{U}")],
    abilities: &[triggered(mutate::THIS_MUTATES, |g, item| effects::draw(g, item, 1), "Whenever this creature mutates, draw a card.")],
    ..oracle::DREAMTAIL_HERON
};
