use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature and two +1/+1 counters on another target creature." (CR 122.1, 608.2b): the
/// counters are put together; each target keeps its own two, and one no longer legal gets none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> = (0..2)
        .filter_map(|slot| targets::object(g, item, slot).map(|creature| (creature, CounterKind::PlusOne, 2)))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], effect),
    ..oracle::STAND_TOGETHER
};
