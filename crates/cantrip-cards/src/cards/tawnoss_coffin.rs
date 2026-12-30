use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature.
/// When this artifact leaves the battlefield or becomes untapped, return that exiled card ..." (CR 406.2, 101.4, 603.7):
/// the creature and every Aura attached to it, whoever controls it, are exiled together; nothing if the target is no
/// longer legal (CR 608.2b). The delayed triggered ability is created whatever was exiled (CR 603.7a) - a token creature
/// has ceased to exist by the time it resolves and leaves its Auras in exile forever (the rulings) - and watches this
/// artifact as the object the ability came from: one that left the battlefield before this resolved never triggers it
/// (CR 603.7a, the ruling). It carries the creature as it was, whose counters are the noted ones as it last existed (CR
/// 113.7a) and whose cards in exile it finds then (CR 400.7, 731.3c), then the Aura cards that reached exile, every card
/// of a merged Aura among them.
fn exile_and_note(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let carried = attach::exile_with_its_auras(g, item.object, creature);
    // With no subject of its own, a "when [event]" ability watches its source (`Delayed::watched`): this artifact.
    g.delayed_trigger_about(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &carried);
    Ok(())
}

/// "When this artifact leaves the battlefield or becomes untapped" (CR 603.7b, 603.6c, 701.26b): the next time the
/// artifact it watches leaves the battlefield or untaps, whichever comes first, and only once.
fn leaves_or_untaps(q: &dyn Query, coffin: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Untapped { permanent } if *permanent == coffin => Fired::PLAIN,
        _ => triggers::this_leaves(q, coffin, event),
    }
}

/// "Return that exiled card to the battlefield under its owner's control tapped with the noted number and kind of counters
/// on it. If you do, return the other exiled cards to the battlefield under their owner's control attached to that
/// permanent." It enters tapped (the ruling: it is not tapped afterwards) with the counters it had as it was exiled (CR 122.6),
/// whatever it is now (the ruling).
fn return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = g.event_objects(item)[0];
    let noted: Vec<(CounterKind, i32)> =
        CounterKind::ALL.iter().map(|&kind| (kind, g.obj(creature).counters(kind))).filter(|&(_, n)| n > 0).collect();
    attach::return_exiled_with_its_auras(g, item, true, &noted)
}

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap this artifact during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        cost("{3}").and(TAP),
        exile_and_note,
        "{3}, {T}: Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature. When this artifact leaves the battlefield or becomes untapped, return that exiled card to the battlefield under its owner's control tapped with the noted number and kind of counters on it. If you do, return the other exiled cards to the battlefield under their owner's control attached to that permanent.",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[triggered(
        when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::UNTAPPED.0), leaves_or_untaps),
        return_them,
        "When this artifact leaves the battlefield or becomes untapped, return that exiled card to the battlefield under its owner's control tapped with the noted number and kind of counters on it. If you do, return the other exiled cards to the battlefield under their owner's control attached to that permanent.",
    )],
    ..oracle::TAWNOSS_COFFIN
};
