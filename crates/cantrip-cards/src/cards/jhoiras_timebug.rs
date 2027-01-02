use cantrip_api::*;
use cantrip_mechanics::{choose, suspend, targets};
use cantrip_oracle as oracle;

/// "Target permanent you control or suspended card you own" (CR 115.1, 702.62b).
fn your_permanent_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    (targets::permanent(q, id) && q.controller(id) == asker.controller)
        || (suspend::suspended_card(q, asker, t) && q.state().obj(id).owner == asker.controller)
}

/// "If that permanent or card has a time counter on it, you may remove a time counter from it or put another time counter on it."
/// (CR 122.1, 608.2d): asked as the ability resolves, only of a permanent or card with one; putting another is not offered where
/// no time counter can be put on it (CR 101.2), and doing neither is always allowed.
fn remove_or_add_a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    if g.state().obj(object).counters(CounterKind::Time) == 0 {
        return Ok(());
    }
    let card = g.card_id(&CARD);
    let mut options = vec![Label::Card(card, 0)];
    if !g.counters_banned(object, item.controller, CounterKind::Time) {
        options.push(Label::Card(card, 1));
    }
    options.push(Label::Card(card, 2));
    let chosen = options[choose::one_of(g, item.controller, item.object, options.clone())? as usize].clone();
    match chosen {
        Label::Card(_, 0) => {
            g.remove_counters(object, CounterKind::Time, 1);
        }
        Label::Card(_, 1) => g.add_counters(object, CounterKind::Time, 1),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Remove a time counter", "Put another time counter on it", "Leave it"],
    abilities: &[ability(
        TAP,
        remove_or_add_a_time_counter,
        "{T}: Choose target permanent you control or suspended card you own. If that permanent or card has a time counter on it, you may remove a time counter from it or put another time counter on it.",
    )
    .targets(&[target(your_permanent_or_suspended_card)])],
    ..oracle::JHOIRAS_TIMEBUG
};
