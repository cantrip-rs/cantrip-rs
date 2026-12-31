use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that blocked or was blocked by a legendary creature this turn" (CR 115.1, 509.3a-b, 509.3d): a creature on the
/// battlefield that, this turn, was declared as the blocker of a legendary attacker or was blocked by a legendary blocker. Asked of
/// the event history: a block declared this turn is a `Blocks` record, read as `becomes_blocked_by`.
fn blocked_or_was_blocked_by_legendary_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::is_a_creature(q, t)
        && q.history().this_turn().iter().any(|r| match (r.event.becomes_blocked_by(), t) {
            (Some((blocker, attacker)), Target::Object(id)) => {
                (blocker == id && q.chars(attacker).supertypes.legendary) || (attacker == id && q.chars(blocker).supertypes.legendary)
            }
            _ => false,
        })
}

/// "Destroy target creature that blocked or was blocked by a legendary creature this turn." (CR 701.8a): an instant, so it may be cast
/// once blockers are declared.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_or_was_blocked_by_legendary_this_turn)], effects::destroy_first_target),
    ..oracle::YOU_CANNOT_PASS
};
