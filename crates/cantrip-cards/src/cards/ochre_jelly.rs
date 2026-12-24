use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "If it had two or more +1/+1 counters on it" (CR 603.4, 400.7): the counters it had as it died, the dead Jelly's last known
/// count (as `undying` reads its own counters once it has left).
fn had_two_or_more_plus_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::PlusOne) >= 2
}

/// "At the beginning of the next end step, create a token that's a copy of it" (CR 603.7, 707.2): the delayed ability is about
/// the Jelly that died.
fn at_next_end_step_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_next_end_step_about(g, item, 0, &[item.object]);
    Ok(())
}

/// "The token enters with half that many +1/+1 counters on it, rounded down" (CR 107.1a, 614.1c): a copy of the Jelly as it
/// last was on the battlefield (CR 707.2, 608.2h), entering with half the +1/+1 counters it had then. Its own "enters with X" adds none:
/// X is 0 for a token (CR 107.3m).
fn create_half_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for jelly in g.event_objects(item).to_vec() {
        let half = g.obj(jelly).counters(CounterKind::PlusOne) / 2;
        g.create_token_copies_with_counters(g.copiable_values(jelly), item.controller, 1, &[(CounterKind::PlusOne, half as i32)])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        THIS_DIES,
        at_next_end_step_copy_it,
        "Split \u{2014} When this creature dies, if it had two or more +1/+1 counters on it, create a token that's a copy of it at the beginning of the next end step. The token enters with half that many +1/+1 counters on it, rounded down.",
    )
    .condition(had_two_or_more_plus_counters)],
    delayed: &[delayed_trigger(
        create_half_copy,
        "create a token that's a copy of it at the beginning of the next end step. The token enters with half that many +1/+1 counters on it, rounded down.",
    )],
    ..oracle::OCHRE_JELLY
};
