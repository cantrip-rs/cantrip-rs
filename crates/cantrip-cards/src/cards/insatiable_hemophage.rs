use cantrip_api::*;
use cantrip_mechanics::mutate;
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, each opponent loses X life and you gain X life, where X is the number of times this creature has
/// mutated" (CR 119.3): each opponent loses X life, and its controller gains X life whatever was lost.
fn drain_by_times_mutated(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = mutate::times_mutated(&*g, item.object) as i32;
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{B}"), "Mutate {2}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, drain_by_times_mutated, "Whenever this creature mutates, each opponent loses X life and you gain X life, where X is the number of times this creature has mutated.")],
    ..oracle::INSATIABLE_HEMOPHAGE
};
