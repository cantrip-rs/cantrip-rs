use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, goad up to one target creature that opponent controls. Put X +1/+1 counters on this creature, where X is the total
/// power of creatures goaded this way" (CR 701.15a, 608.2h): the powers are added up as the ability resolves, signed (CR 107.1b),
/// and a target that is no longer legal is not goaded and adds nothing.
fn goad_each_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    goad::goad_each(g, item, &creatures);
    let total = creatures.iter().filter_map(|&creature| g.chars(creature).power).sum();
    g.add_counters(item.object, CounterKind::PlusOne, total);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        goad_each_and_grow,
        "When this creature enters, for each opponent, goad up to one target creature that opponent controls. Put X +1/+1 counters on this creature, where X is the total power of creatures goaded this way.",
    )
    .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT])],
    ..oracle::HAVOC_EATER
};
