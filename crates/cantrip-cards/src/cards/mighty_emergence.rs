use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("MightyEmergence", "put two +1/+1 counters on the creature that entered?", "", "Put two counters", "Don't");

/// "Whenever a creature you control with power 5 or greater enters" (CR 603.6a): the creature that entered under your control
/// (`triggers::creature_you_control_enters`, its subject), whose power as it entered is 5 or more, static abilities and the
/// counters it entered with included (`Query::chars` as it is on the battlefield); a later change to its power does not matter.
fn a_creature_you_control_with_power_five_or_more_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).power.is_some_and(|power| power >= 5).then_some(fired)
}

/// "You may put two +1/+1 counters on it" (CR 122.1, 603.5): the ability's controller decides as it resolves, and only a creature
/// still on the battlefield gets the counters; one that has left is a new object (CR 400.7), so nothing is asked and nothing is put.
fn may_put_two_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_you_control_with_power_five_or_more_enters),
        may_put_two_counters_on_it,
        "Whenever a creature you control with power 5 or greater enters, you may put two +1/+1 counters on it.",
    )],
    ..oracle::MIGHTY_EMERGENCE
};
