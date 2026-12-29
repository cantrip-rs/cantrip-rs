use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Dragon you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2): a
/// permanent with the Dragon type, this creature among them (`triggers::permanent_you_control_targeted_by_an_opponent`); the
/// opponent is the trigger's subject ("that player").
fn your_dragon_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let permanent = triggers::permanent_you_control_targeted_by_an_opponent(q, me, event)?.subject.object()?;
    let Event::BecameTarget { controller, .. } = *event else { return None };
    if q.chars(permanent).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) { Fired::about(Target::Player(controller)) } else { None }
}

/// "Target nonland permanent that player controls" (CR 603.3d).
fn nonland_permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && !q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, your_dragon_targeted_by_an_opponent),
        effects::destroy_first_target,
        "Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls.",
    )
    .targets(&[target(nonland_permanent_that_player_controls)])],
    ..oracle::SCALELORD_RECKONER
};
