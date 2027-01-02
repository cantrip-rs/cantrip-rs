use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies or is put into the command zone, if it had one or more +1/+1 counters on it" (CR 603.6c,
/// 603.10a, 603.4): looked back on, so judged as the creature last was on the battlefield, under the controller it last had. Reyhan
/// herself is one, and sees what leaves with her. A commander that dies and is then moved to the command zone (CR 903.9a) left the
/// battlefield once.
fn your_creature_with_counters_dies_or_goes_to_the_command_zone(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Command))
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).controller == me.controller
                && q.obj(*old).counters(CounterKind::PlusOne) > 0 =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "You may put that many +1/+1 counters on target creature" (CR 608.2h): the number it had as it last was.
fn may_put_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let Target::Object(gone) = item.subject else { return Ok(()) };
    let n = g.obj(gone).counters(CounterKind::PlusOne);
    // The question's number is a caption only; every counter is put.
    let asked = Purpose::PutCounters(CounterKind::PlusOne, u8::try_from(n).unwrap_or(u8::MAX));
    if effects::ask_may(g, item.controller, item.object, asked)? {
        g.add_counters(creature, CounterKind::PlusOne, n);
    }
    Ok(())
}

/// Partner is the core's.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, your_creature_with_counters_dies_or_goes_to_the_command_zone),
        may_put_that_many,
        "Whenever a creature you control dies or is put into the command zone, if it had one or more +1/+1 counters on it, you may put that many +1/+1 counters on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::REYHAN_LAST_OF_THE_ABZAN
};
