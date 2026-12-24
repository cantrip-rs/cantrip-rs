use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, choose a counter on a permanent you control. Put a counter of that kind on target permanent you
/// control if it doesn't have a counter of that kind on it" (CR 508.1m, 122.1): the kind is chosen as this resolves, from the kinds
/// of counters on permanents its controller controls then; with one kind there is no choice to make.
fn put_a_counter_of_a_chosen_kind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let mut kinds: Vec<CounterKind> = Vec::new();
    for id in g.permanents_of(item.controller) {
        for (kind, _) in g.obj(id).counter_kinds() {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    let kind = match kinds[..] {
        [] => return Ok(()),
        [only] => only,
        _ => {
            let labels: Vec<Label> = kinds.iter().map(|&kind| Label::Counter(kind)).collect();
            kinds[choose::one_of(g, item.controller, item.object, labels)? as usize]
        }
    };
    if g.obj(target).counters(kind) <= 0 {
        g.add_counters(target, kind, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        put_a_counter_of_a_chosen_kind,
        "Whenever this creature attacks, choose a counter on a permanent you control. Put a counter of that kind on target permanent you control if it doesn't have a counter of that kind on it.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::AVEN_COURIER
};
