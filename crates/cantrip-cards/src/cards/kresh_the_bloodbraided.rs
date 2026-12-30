use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "KreshCounters",
    "put X +1/+1 counters on Kresh, where X is that creature's power?",
    "X +1/+1 counters on Kresh",
    "Put the counters",
    "Don't",
);

/// "Whenever another creature dies" (CR 700.4, 603.10a): the creature that died, as it last was on the battlefield, is the trigger's
/// subject, so the ability can read its power (CR 608.2h). Kresh's own death does not count, since the ability is about "another"
/// creature; any creature counts whoever controlled it, a token included. Kresh's ability is about the dead creature.
fn another_creature_dies_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let died = triggers::dying(q, me.source, triggers::Which::Another, event, |q, id| q.chars(id).is(CardType::Creature))?;
    Fired::about(Target::Object(died))
}

/// "You may put X +1/+1 counters on Kresh, where X is that creature's power" (CR 603.5, 608.2h, 107.1b, 122.1): X is the power
/// the dead creature had as it last was on the battlefield, read as the ability resolves; the choice is made then, and a power of
/// 0 or less puts none, so there is nothing to choose.
fn may_put_counters_equal_to_that_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let x = targets::power_or_last_known(g, died).max(0);
    if x > 0 && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_counters(item.object, CounterKind::PlusOne, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_dies_about_it),
        may_put_counters_equal_to_that_creatures_power,
        "Whenever another creature dies, you may put X +1/+1 counters on Kresh, where X is that creature's power.",
    )],
    ..oracle::KRESH_THE_BLOODBRAIDED
};
