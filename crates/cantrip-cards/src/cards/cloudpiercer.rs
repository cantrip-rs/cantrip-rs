use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{R}"), "Mutate {3}{R}")],
    abilities: &[triggered(mutate::THIS_MUTATES, |g, item| effects::may_discard_to_draw(g, item, 1), "Whenever this creature mutates, you may discard a card. If you do, draw a card.")],
    ..oracle::CLOUDPIERCER
};
