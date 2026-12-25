use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another red creature you control enters" (CR 603.6a): another creature you control as it entered, and red as it is on
/// the battlefield. The entering creature is the trigger's subject.
fn another_red_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).colors.has(q.words(me.source).color(Color::Red)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_red_creature_you_control_enters),
        effects::this_gets::<1, 0>,
        "Whenever another red creature you control enters, this creature gets +1/+0 until end of turn.",
    )],
    ..oracle::FOUNDRY_STREET_DENIZEN
};
