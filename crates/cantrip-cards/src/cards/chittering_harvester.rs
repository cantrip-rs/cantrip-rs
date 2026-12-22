use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, mutate};
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, each opponent sacrifices a creature of their choice" (CR 701.21a): each opponent of its
/// controller sacrifices one creature they control.
fn each_opponent_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{4}{B}"), "Mutate {4}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, each_opponent_sacrifices_a_creature, "Whenever this creature mutates, each opponent sacrifices a creature of their choice.")],
    ..oracle::CHITTERING_HARVESTER
};
