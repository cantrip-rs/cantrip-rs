use cantrip_api::*;
use cantrip_mechanics::{commander, effects, triggers};
use cantrip_oracle as oracle;

/// "The Swarmlord enters with two +1/+1 counters on it for each time you've cast your commander from the command zone this game" (CR
/// 614.1c, 903.8): "you" is the player it enters under. Where it is that player's commander, the cast it enters by counts.
fn enters_with_two_counters_for_each_commander_cast(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let casts = commander::times_cast_from_the_command_zone(&*g, entering.controller);
    entering.counters[CounterKind::PlusOne as usize] += 2 * casts as i32;
    Ok(())
}

/// "Whenever a creature you control with a counter on it dies" (CR 603.10a, 700.4): a counter of any kind, as it last was on the
/// battlefield; this creature too.
fn creature_you_control_with_a_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).has_counters() => triggers::creature_you_control_dies(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_two_counters_for_each_commander_cast),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_a_counter_dies),
        |g, item| effects::draw(g, item, 1),
        "Xenos Cunning — Whenever a creature you control with a counter on it dies, draw a card.",
    )],
    ..oracle::THE_SWARMLORD
};
