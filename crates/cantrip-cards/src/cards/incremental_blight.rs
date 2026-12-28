use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on target creature, two -1/-1 counters on another target creature, and three -1/-1 counters on a
/// third target creature." (CR 122.1, 115.3, 608.2b, 608.2h): the counters are put together; each target keeps its own
/// number, and one that is no longer legal gets none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> = (0..3)
        .filter_map(|slot| targets::object(g, item, slot).map(|creature| (creature, CounterKind::MinusOne, slot as i32 + 1)))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN],
        effect,
    ),
    ..oracle::INCREMENTAL_BLIGHT
};
