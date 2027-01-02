use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature that blocked or was blocked by a legendary creature this turn" (CR 115.1): legendary as the block was made, whatever
/// it has become since and wherever it has gone (the rulings of 2023-06-16).
fn blocked_or_was_blocked_by_legendary_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::is_a_creature(q, t)
        && matches!(t, Target::Object(id) if history::blocked_or_was_blocked_by_this_turn(q, id, |other| other.supertypes.legendary))
}

/// "Destroy target creature that blocked or was blocked by a legendary creature this turn." (CR 701.8a): an instant, so it may be cast
/// once blockers are declared.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_or_was_blocked_by_legendary_this_turn)], effects::destroy_first_target),
    ..oracle::YOU_CANNOT_PASS
};
