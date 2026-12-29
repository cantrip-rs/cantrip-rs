use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another green creature you control enters" (CR 603.6a, 105.2): another creature you control as it entered, and green
/// as it is on the battlefield, the word read through the words of this creature's text (CR 612.2).
fn another_green_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).colors.has(q.words(me.source).color(Color::Green)).then_some(fired)
}

/// "Whenever another green creature you control enters, put a +1/+1 counter on target creature." (CR 603.6a, 603.3d): the target,
/// this creature or the one that entered among them (the rulings), is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_green_creature_you_control_enters),
        effects::plus_one_counter_on_target,
        "Whenever another green creature you control enters, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::IVY_LANE_DENIZEN
};
