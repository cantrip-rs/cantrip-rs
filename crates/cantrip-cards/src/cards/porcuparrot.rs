use cantrip_api::*;
use cantrip_mechanics::{damage_target, mutate, targets};
use cantrip_oracle as oracle;

/// "{T}: This creature deals X damage to any target, where X is the number of times this creature has mutated" (CR 120.3, 702.140):
/// the damage comes from this creature, X counting every merge it has been part of.
fn deal_damage_by_times_mutated(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = mutate::times_mutated(&*g, item.object);
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{R}"), "Mutate {2}{R}")],
    abilities: &[ability(TAP, deal_damage_by_times_mutated, "{T}: This creature deals X damage to any target, where X is the number of times this creature has mutated.")
        .targets(&[targets::ANY])],
    ..oracle::PORCUPARROT
};
