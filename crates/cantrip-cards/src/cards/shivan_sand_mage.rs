use cantrip_api::*;
use cantrip_mechanics::{suspend, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target permanent or suspended card" (CR 115.1, 702.62b).
fn permanent_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t.object().is_some_and(|id| targets::permanent(q, id)) || suspend::suspended_card(q, asker, t)
}

/// "Target permanent with a time counter on it or suspended card" (CR 115.1, 702.62b).
fn permanent_with_a_time_counter_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    permanent_or_suspended_card(q, asker, t) && t.object().is_some_and(|id| q.obj(id).counters(CounterKind::Time) > 0)
}

/// "Remove two time counters from" the target (CR 122.1), as many as it has if it has fewer (CR 609.3).
fn remove_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = targets::object(g, item, 0) {
        g.remove_counters(id, CounterKind::Time, 2);
    }
    Ok(())
}

/// "Put two time counters on" the target (CR 122.1).
fn put_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = targets::object(g, item, 0) {
        g.add_counters(id, CounterKind::Time, 2);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(remove_two, "Remove two time counters from target permanent or suspended card.").targets(&[target(permanent_or_suspended_card)]),
    mode(put_two, "Put two time counters on target permanent with a time counter on it or suspended card.")
        .targets(&[target(permanent_with_a_time_counter_or_suspended_card)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            THIS_ENTERS,
            &MODAL,
            "When this creature enters, choose one \u{2014}\n\u{2022} Remove two time counters from target permanent or suspended card.\n\u{2022} Put two time counters on target permanent with a time counter on it or suspended card.",
        ),
        suspend::ability(mana("{R}"), "Suspend 4\u{2014}{R}"),
    ],
    suspend: Some(SuspendDef { count: 4, cost: mana("{R}") }),
    ..oracle::SHIVAN_SAND_MAGE
};
