use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature that blocked or was blocked by a Zombie this turn" (CR 115.1, 509.1g): what the other creature was as the block was
/// made, whatever it has become since and wherever it has gone (the rulings of 2017-04-18). The type is a word of the asking object's
/// text (CR 612.2).
fn blocked_or_was_blocked_by_a_zombie_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let zombie = q.words(asker.source).subtype(Subtype::Zombie);
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if history::blocked_or_was_blocked_by_this_turn(q, id, |other| other.has_subtype(zombie)))
}

/// "Exile target creature that blocked or was blocked by a Zombie this turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_or_was_blocked_by_a_zombie_this_turn)], effects::exile_first_target),
    ..oracle::TIME_TO_REFLECT
};
