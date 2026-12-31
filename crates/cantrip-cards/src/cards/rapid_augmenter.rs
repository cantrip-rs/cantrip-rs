use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, history, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control with base power 1 enters" (CR 603.6a): the creature that entered, another creature than this
/// one, under your control, whose base power is 1 (its base characteristics, not the power that continuous effects give it).
fn another_base_power_one_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    (q.chars(*new).base_power == Some(1)).then_some(fired)
}

/// "Whenever another creature you control enters, if it wasn't cast" (CR 603.6a, 601.2): the creature that entered, when no `Cast`
/// record is about it. A creature put onto the battlefield by an effect (Reanimate) was never cast (CR 400.7, 601.2a).
/// The "if" (CR 603.4) is asked of the creature as it enters, and its answer never changes, as Preston, the Vanisher does.
fn another_creature_you_control_enters_without_being_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    history::cast_of(q, *new).is_none().then_some(fired)
}

/// "It gains haste until end of turn" (CR 611.2a, 514.2): the creature the trigger is about; if it has left the battlefield by now it is
/// a new object (CR 400.7), and nothing gains haste. Dragon Tempest prints the same.
fn hasten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    haste_until_end_of_turn(g, item.object, creature);
    Ok(())
}

/// "Put a +1/+1 counter on this creature and this creature can't be blocked this turn" (CR 509.1b, 611.2c): both changes are made in one
/// instruction, so the counter and the effect that makes this creature unblockable are judged together (as Lockjaw's are).
fn counter_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::plus_one_counter_on_this(g, item)?;
        effects::this_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_base_power_one_creature_you_control_enters),
            hasten,
            "Whenever another creature you control with base power 1 enters, it gains haste until end of turn.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_enters_without_being_cast),
            counter_and_cant_be_blocked,
            "Whenever another creature you control enters, if it wasn't cast, put a +1/+1 counter on this creature and this creature can't be blocked this turn.",
        ),
    ],
    ..oracle::RAPID_AUGMENTER
};
