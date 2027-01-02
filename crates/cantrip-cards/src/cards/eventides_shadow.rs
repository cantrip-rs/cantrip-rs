use cantrip_api::*;
use cantrip_mechanics::counters;
use cantrip_oracle as oracle;

/// "Remove any number of counters from among permanents on the battlefield. You draw cards and lose life equal to the number
/// of counters removed this way." (CR 122.1, 608.2d, 608.2c): the caster chooses which counters, of any kinds, from any
/// permanents (anyone's), from none to all of them. What "this way" counts is what came off.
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
    let removed = counters::remove_any_number(g, item, pools)?;
    g.end_sentence();
    g.draw(item.controller, removed.max(0) as u32);
    g.lose_life(item.controller, removed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EVENTIDES_SHADOW };
