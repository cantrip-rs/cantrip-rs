use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Remove any number of counters from among permanents on the battlefield. You draw cards and lose life equal to the number
/// of counters removed this way." (CR 122.1, 608.2d, 608.2c): the caster chooses which counters, of any kinds, from any
/// permanents (anyone's), from none to all of them, and they come off together. What "this way" counts is what came off.
/// Nothing is asked when no permanent has a counter.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut pools: Vec<CounterPool> = Vec::new();
    for &object in g.state().battlefield() {
        for kind in CounterKind::ALL {
            let count = g.obj(object).counters(kind);
            if count > 0 {
                pools.push(CounterPool { object, kind, count: count as u32 });
            }
        }
    }
    if pools.is_empty() {
        return Ok(());
    }
    let total = pools.iter().map(|pool| pool.count).sum();
    // The core has checked the answer against the question: it is the counters chosen.
    let Answer::Counters(taken) = g.ask(item.controller, RequestKind::RemoveCounters { source: item.object, pools, total, up_to: true, onto: None })? else { return Ok(()) };
    let before: Vec<i32> = taken.iter().map(|&(object, kind, _)| g.obj(object).counters(kind)).collect();
    let parts: Vec<Together> = taken.iter().map(|&(from, kind, count)| Together::RemoveCounters { from, kind, count }).collect();
    g.together(&parts);
    let removed: i32 = taken.iter().zip(before).map(|(&(object, kind, _), had)| had - g.obj(object).counters(kind)).sum();
    g.end_sentence();
    g.draw(item.controller, removed.max(0) as u32);
    g.lose_life(item.controller, removed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EVENTIDES_SHADOW };
