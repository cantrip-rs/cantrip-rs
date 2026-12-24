use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever another white creature you control enters" (CR 603.6a, 105.2): a creature other than this one, under your control
/// as it enters, that is white. The colour is read from the card's own word, as the other colour triggers read theirs.
fn another_white_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Creature)
                && q.chars(*new).colors.has(q.words(me.source).color(Color::White)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever another white creature you control enters, tap target creature an opponent controls." (CR 603.6a, 701.26a): the
/// creature an opponent controls is a target as the trigger goes on the stack, and it is tapped only if still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_white_creature_you_control_enters),
        effects::tap_targets,
        "Whenever another white creature you control enters, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::COURT_STREET_DENIZEN
};
