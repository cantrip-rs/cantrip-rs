use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power 2 or less enters" (CR 603.6a): Ezuri itself too, its power read as it is on the
/// battlefield.
fn a_creature_you_control_with_power_two_or_less_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    q.chars(fired.subject.object()?).power.is_some_and(|power| power <= 2).then_some(fired)
}

/// "At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is the number of
/// experience counters you have" (CR 122.1, 603.2, 608.2h): X is read as the ability resolves, from the controller's experience
/// counters at that time. Nothing happens if the target is no longer legal (CR 608.2b).
fn put_counters_equal_to_your_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let count = g.state().player(item.controller).experience();
    g.add_counters(creature, CounterKind::PlusOne, count as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_you_control_with_power_two_or_less_enters),
            effects::get_an_experience_counter,
            "Whenever a creature you control with power 2 or less enters, you get an experience counter.",
        ),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            put_counters_equal_to_your_experience,
            "At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is the number of experience counters you have.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::EZURI_CLAW_OF_PROGRESS
};
