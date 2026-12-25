use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes the target of an instant or sorcery spell" (CR 115.1, 603.2c): a creature on the
/// battlefield that its controller controls becomes the target of a spell (not an ability: `ability` is false) whose card is an
/// instant or a sorcery, by anyone. The creature is the event's subject. A creature spell, or a permanent spell, is no such spell.
fn creature_you_control_targeted_by_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), by, ability: false, .. }
            if q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller
                && q.chars(*t).is(CardType::Creature)
                && (q.chars(*by).is(CardType::Instant) || q.chars(*by).is(CardType::Sorcery)) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, creature_you_control_targeted_by_instant_or_sorcery),
        triggers::subject_gets::<3, 3>,
        "Whenever a creature you control becomes the target of an instant or sorcery spell, that creature gets +3/+3 until end of turn.",
    )],
    ..oracle::WILD_DEFIANCE
};
