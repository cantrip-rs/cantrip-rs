use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies" (CR 700.4, 603.10a): a creature that was on the battlefield under your control and is
/// now in its owner's graveyard, looked back on as it last was on the battlefield, and it is the trigger's subject
/// (`Target::Object`), so its power is read as it last was.
fn a_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| q.chars(old).is(CardType::Creature))?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

/// "Put X +1/+1 counters on target creature you control, where X is the power of the creature that died" (CR 122.1, 608.2h): X is
/// the dead creature's power as it last was on the battlefield (`targets::power_or_last_known`, CR 113.7a); below 0 it
/// puts none (CR 107.1b). A target that is no longer a legal target as it resolves gets nothing (CR 608.2b).
fn counters_equal_to_the_dead_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(dead)) = (targets::object(g, item, 0), item.subject.object()) else { return Ok(()) };
    let x = targets::power_or_last_known(g, dead);
    g.add_counters(creature, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_you_control_dies),
        counters_equal_to_the_dead_creatures_power,
        "Whenever a creature you control dies, put X +1/+1 counters on target creature you control, where X is the power of the creature that died.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::DEATHS_PRESENCE
};
