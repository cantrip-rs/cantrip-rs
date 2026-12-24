use cantrip_api::*;
use cantrip_mechanics::suspend::is_suspended;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "+1/+1 for each time counter on it" (CR 613.4c, 122.1): counted each time the layer is, so a counter put on it counts at once.
fn one_per_time_counter(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(source).counters(CounterKind::Time);
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Put a time counter on it for each suspended card you own and each other permanent you control with a time counter on it"
/// (CR 122.1, 702.62b): both counted as the ability resolves. A suspended card is one in exile with suspend and a time counter
/// on it; the permanents need neither suspend nor vanishing.
fn bad_wolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let permanents = g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.obj(id).counters(CounterKind::Time) > 0).count();
    let suspended = g.state().zone(Zone::exile(you)).iter().filter(|&&id| is_suspended(g, id)).count();
    let n = i32::try_from(permanents + suspended).unwrap_or(i32::MAX);
    g.add_counters(item.object, CounterKind::Time, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        bad_wolf,
        "Bad Wolf \u{2014} Whenever Rose Tyler attacks, put a time counter on it for each suspended card you own and each other permanent you control with a time counter on it.",
    )],
    statics: &[static_ability(Layer::PtModify, statics::itself, one_per_time_counter, "Rose Tyler gets +1/+1 for each time counter on it.")],
    ..oracle::ROSE_TYLER
};
