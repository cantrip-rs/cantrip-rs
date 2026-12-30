use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "HamletbackGoliathCounters",
    "put X +1/+1 counters on this creature, where X is the entering creature's power?",
    "X +1/+1 counters on this creature",
    "Put the counters",
    "Don't",
);

/// "Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power." (CR 603.6a,
/// 608.2d): the entering creature is the trigger's subject, and X is its power as the ability resolves, or as it last was on the
/// battlefield if it has left (CR 608.2h); a power of 0 or less puts none (CR 107.1b), so there is nothing to choose. The choice
/// is made as it resolves. Oracle's "another" means the Goliath entering itself does not trigger.
fn may_put_counters_equal_to_that_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0);
    if x > 0 && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_counters(item.object, CounterKind::PlusOne, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_ENTERS,
        may_put_counters_equal_to_that_creatures_power,
        "Whenever another creature enters, you may put X +1/+1 counters on this creature, where X is that creature's power.",
    )],
    ..oracle::HAMLETBACK_GOLIATH
};
