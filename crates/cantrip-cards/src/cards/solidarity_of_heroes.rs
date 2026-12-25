use cantrip_api::*;
use cantrip_mechanics::{double, strive, targets};
use cantrip_oracle as oracle;

/// "Choose any number of target creatures. Double the number of +1/+1 counters on each of them." (CR 701.10e, 608.2b): every
/// target still legal as the spell resolves has its +1/+1 counters doubled, each count read before any is doubled.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    double::counters(g, &creatures, CounterKind::PlusOne);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{G} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{G}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effect),
    ..oracle::SOLIDARITY_OF_HEROES
};
