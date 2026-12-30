use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Whenever an opponent puts one or more counters on a creature they control" (CR 603.2c, 122.6), those it enters with included: the
/// player who puts them is an opponent and controls the creature. The counters put on one creature together are one trigger, whatever
/// their kinds (`history::counters_put_together`).
fn an_opponent_puts_counters_on_their_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersPut { object, amount, by, types, .. }
            if amount > 0
                && types.has(CardType::Creature)
                && q.controller(object) == by
                && q.state().opponents(me.controller).any(|opponent| opponent == by) =>
        {
            Some(Fired { subject: Target::Object(object), data: [1, q.history().head()] })
        }
        _ => None,
    }
}

/// "They put the same number and kind of counters on this creature" (CR 122.6): the opponent puts them (the ruling), all together, as
/// many of each kind as were put on theirs.
fn they_put_the_same_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let put = history::counters_put_together(g, item, |by| opponents.contains(&by));
    let same: Vec<(PlayerId, ObjectId, CounterKind, i32)> = put.into_iter().map(|(by, kind, n)| (by, item.object, kind, n)).collect();
    g.add_counters_together_by(&same);
    Ok(())
}

/// Flash is the core's.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, an_opponent_puts_counters_on_their_creature),
        they_put_the_same_on_this,
        "Whenever an opponent puts one or more counters on a creature they control, they put the same number and kind of counters on this creature.",
    )
    .sums_per_subject()],
    ..oracle::BOLD_PLAGIARIST
};
