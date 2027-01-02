use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another green creature you control enters" (CR 603.6a, 105.2): green as it is on the battlefield, the word read
/// through the words of this creature's text (CR 612.2).
fn another_green_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).colors.has(q.words(me.source).color(Color::Green)).then_some(fired)
}

/// "Put a +1/+1 counter on Yorvo. Then if that creature's power is greater than Yorvo's power, put another +1/+1 counter on
/// Yorvo." (CR 608.2c, 608.2h): the powers are compared after the first counter is on; a creature that has left is compared
/// as it last was (the rulings).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if g.chars(creature).power > g.chars(item.object).power {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_green_creature_you_control_enters),
        grow,
        "Whenever another green creature you control enters, put a +1/+1 counter on Yorvo. Then if that creature's power is greater than Yorvo's power, put another +1/+1 counter on Yorvo.",
    )],
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    ..oracle::YORVO_LORD_OF_GARENBRIG
};
