use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Since your last turn ended" (CR 500.1): the object entered the battlefield in a later turn than the most recent one the spell's
/// controller took before this one. With no such turn yet, any arrival counts.
fn entered_since_your_last_turn_ended(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let ended = history::last_turn_of(q, asker.controller).last().map(|r| r.turn);
    q.history().all().iter().any(|r| ended.is_none_or(|turn| r.turn > turn) && matches!(r.event, Event::Entered { permanent, .. } if permanent == id))
}

/// "Target nonblack creature that entered since your last turn ended" (CR 115.1, 105.2): a creature that is not black (the color
/// read through this card's own text, CR 612), of those that entered since then.
fn nonblack_creature_entered_since_your_last_turn_ended(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)) && entered_since_your_last_turn_ended(q, asker, id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonblack_creature_entered_since_your_last_turn_ended)], effects::destroy_first_target),
    ..oracle::PREMATURE_BURIAL
};
