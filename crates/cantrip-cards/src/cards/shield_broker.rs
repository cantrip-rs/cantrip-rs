use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target noncommander creature you don't control" (CR 115.1, 903.3): a creature another player controls that is no commander.
fn noncommander_creature_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_DONT_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.obj(id).commander)
}

/// "Put a shield counter on target noncommander creature you don't control. You gain control of that creature for as long as it has
/// a shield counter on it." (CR 122.1c, 611.2b, 613.1b): the counter is in place before the control begins, and the control ends for
/// good with the last shield counter, whoever's; if none could be put on it, and it has none, the control never begins.
fn shield_and_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Shield, 1);
    g.end_sentence();
    g.gain_control(item.object, creature, item.controller, Duration::WhileCounter(CounterKind::Shield));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        shield_and_take,
        "When this creature enters, put a shield counter on target noncommander creature you don't control. You gain control of that creature for as long as it has a shield counter on it.",
    )
    .targets(&[target(noncommander_creature_you_dont_control)])],
    ..oracle::SHIELD_BROKER
};
