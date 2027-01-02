use cantrip_api::*;
use cantrip_mechanics::{boast, choose, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Put a lore counter on target Saga you control or remove one from it." (CR 122.1): the controller chooses which as the
/// ability resolves, not as it is activated (CR 608.2d). A Saga with no lore counter has none to remove, and one that
/// can't have a counter put on it (Solemnity) can only lose one: an impossible option can't be chosen (CR 608.2d), so the other is
/// done and nothing is asked. Putting one on can trigger a chapter
/// ability (CR 715.2b); removing one triggers none.
fn put_a_lore_counter_or_remove_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(saga) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let can_remove = g.obj(saga).counters(CounterKind::Lore) > 0;
    let can_put = !g.counters_banned(saga, g.controller(saga), CounterKind::Lore);
    if can_remove && (!can_put || choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 1) {
        g.remove_counters(saga, CounterKind::Lore, 1);
    } else {
        g.add_counters(saga, CounterKind::Lore, 1);
    }
    Ok(())
}

/// "Whenever you put a lore counter on a Saga you control" (CR 122.1, 603.2): the counter a Saga enters with and the one the
/// turn puts on it are put by its controller too (CR 122.6a, 715.3c). Several put on at once trigger once for each of them
/// (CR 603.2c; `each_counter`).
fn you_put_a_lore_counter_on_a_saga_you_control(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let me = q.controller(source);
    match event {
        Event::CountersPut { object, kind: CounterKind::Lore, by, .. }
            if *by == me && q.controller(*object) == me && q.chars(*object).has_subtype(Subtype::Saga) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        boast::ability(
            "Boast \u{2014} {1}: Put a lore counter on target Saga you control or remove one from it. (Activate only if this creature attacked this turn and only once each turn.)",
            cost("{1}"),
            &[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Saga) }>)],
            put_a_lore_counter_or_remove_one,
        ),
        triggered(
            when(EventMask::COUNTERS, you_put_a_lore_counter_on_a_saga_you_control).each_counter(),
            effects::plus_one_counter_on_target,
            "Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other target creature.",
        )
        .targets(&[up_to_one(targets::other_creature_filter)]),
    ],
    labels: &["Put a lore counter on it", "Remove a lore counter from it"],
    ..oracle::SIGURD_JARL_OF_RAVENSTHORPE
};
