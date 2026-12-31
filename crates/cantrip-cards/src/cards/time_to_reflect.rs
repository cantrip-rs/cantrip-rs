use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that blocked or was blocked by a Zombie this turn" (CR 115.1, 509.1g): asked of this turn's blocks, so it holds
/// once either creature has left combat, and once the Zombie has left the battlefield (it is a Zombie as it last was there). A
/// Zombie that entered the battlefield blocking blocks its attacker but never "blocked" it (CR 509.4), so it counts for the
/// attacker alone. The history keeps no types with a block: a creature still there is judged by the types it has now.
fn blocked_or_was_blocked_by_a_zombie_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let zombie = q.words(asker.source).subtype(Subtype::Zombie);
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.history().select(EventQuery::kind(EventMask::BLOCKS).object(id).this_turn()).any(|r| {
            let other = match r.event {
                Event::Blocks { blocker, attacker, .. } if blocker == id => Some(attacker),
                event => event.becomes_blocked_by().filter(|&(_, attacker)| attacker == id).map(|(blocker, _)| blocker),
            };
            other.is_some_and(|other| q.chars(other).has_subtype(zombie))
        }))
}

/// "Exile target creature that blocked or was blocked by a Zombie this turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_or_was_blocked_by_a_zombie_this_turn)], effects::exile_first_target),
    ..oracle::TIME_TO_REFLECT
};
