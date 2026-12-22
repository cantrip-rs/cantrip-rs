use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{1}{U}"), "Mutate {1}{U}")],
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| effects::draw(g, item, 1), "Whenever this creature deals combat damage to a player, draw a card.")],
    ..oracle::SEA_DASHER_OCTOPUS
};
