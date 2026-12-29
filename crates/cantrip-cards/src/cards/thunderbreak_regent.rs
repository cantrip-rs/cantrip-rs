use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Dragon you control becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): each Dragon
/// that becomes a target is its own event (`triggers::permanent_you_control_targeted_by_an_opponent`). The Dragon is a permanent
/// with that subtype, read through this card's words (CR 612); the trigger is about the player who controls the spell or ability
/// ("that player").
fn a_dragon_of_yours_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let permanent = triggers::permanent_you_control_targeted_by_an_opponent(q, me, event)?.subject.object()?;
    let Event::BecameTarget { controller, .. } = *event else { return None };
    if q.chars(permanent).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) { Fired::about(Target::Player(controller)) } else { None }
}

/// "... this creature deals 3 damage to that player." (CR 120.3)
fn three_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, a_dragon_of_yours_targeted_by_an_opponent),
        three_damage_to_that_player,
        "Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, this creature deals 3 damage to that player.",
    )],
    ..oracle::THUNDERBREAK_REGENT
};
