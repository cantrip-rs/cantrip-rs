use cantrip_api::*;
use cantrip_mechanics::effects::pump_creatures_where;
use cantrip_oracle as oracle;

/// "Each creature that blocked this turn gets -1/-1 until end of turn." (CR 509.1g, 611.2c): asked of the turn's history, so a creature
/// counts after combat too, once however many creatures it blocked.
fn each_creature_that_blocked_gets_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_creatures_where(g, item.object, blocked_this_turn, -1, -1);
    Ok(())
}

/// Whether `creature` was the blocker in one of this turn's blocks: having been blocked is not enough.
fn blocked_this_turn(g: &dyn Game, creature: ObjectId) -> bool {
    g.history()
        .select(EventQuery::kind(EventMask::BLOCKS).object(creature).this_turn())
        .any(|record| matches!(record.event, Event::Blocks { blocker, .. } if blocker == creature))
}

pub static DEMONIC_STENCH: CardDef = CardDef {
    spell: spell(&[], each_creature_that_blocked_gets_minus_one),
    ..oracle::DEMONIC_STENCH
};

/// "Whenever one or more creatures you control become blocked" (CR 509.3c, 603.2c): the ability is `once_per_batch`, so blocks declared
/// together trigger it once.
fn creature_you_control_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if q.controller(*attacker) == asker.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Each blocking creature gets -1/-1 until end of turn." (CR 509.1g, 611.2c): every creature that is blocking as the ability resolves,
/// whichever attacker it blocks.
fn each_blocking_creature_gets_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_creatures_where(g, item.object, |g, id| g.is_blocking(id), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, creature_you_control_becomes_blocked),
        each_blocking_creature_gets_minus_one,
        "Whenever one or more creatures you control become blocked, each blocking creature gets -1/-1 until end of turn.",
    )
    .once_per_batch()],
    adventure: Some(&DEMONIC_STENCH),
    ..oracle::HEZROU
};

pub static EXTRA: &[&CardDef] = &[&DEMONIC_STENCH];
