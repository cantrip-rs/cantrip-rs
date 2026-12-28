//! Excess damage dealt to something else instead (CR 120.4a): "If excess damage would be dealt to that creature this way, instead that
//! damage is dealt to [another recipient]." The damage event is changed first of all, before any replacement or prevention effect
//! is looked at, and what is left of it is dealt to both recipients at once.

use cantrip_api::*;

/// Lethal damage for a creature with `marked` damage (CR 120.4a, 510.1c): what is left of `lethal`, the damage lethal to it with
/// none marked (`Game::lethal_damage`), never less than none, and no more than 1 from a source with deathtouch (CR 702.2b).
fn lethal_damage(lethal: i32, marked: u32, deathtouch: bool) -> u32 {
    let left = (i64::from(lethal) - i64::from(marked)).clamp(0, i64::from(u32::MAX)) as u32;
    if deathtouch { left.min(1) } else { left }
}

/// The most of `source`'s damage that would not be excess damage dealt to `permanent` (CR 120.4a): for a creature, its toughness (or
/// what else determines lethal damage to it, `Game::lethal_damage`) less the damage marked on it, or 1 if that is more than 1 and `source` has deathtouch (CR 702.2b); for a planeswalker or a battle, its
/// loyalty or defense. The least of those that apply, as the excess is the greatest of them.
pub fn damage_without_excess(q: &dyn Game, source: ObjectId, permanent: ObjectId) -> u32 {
    let (chars, obj) = (q.chars(permanent), q.obj(permanent));
    let lethal = || lethal_damage(q.lethal_damage(permanent), obj.damage, q.chars(source).has(Keyword::Deathtouch));
    let counters = |kind| obj.counters(kind).max(0) as u32;
    [
        chars.is(CardType::Creature).then(lethal),
        chars.is(CardType::Planeswalker).then(|| counters(CounterKind::Loyalty)),
        chars.is(CardType::Battle).then(|| counters(CounterKind::Defense)),
    ]
    .into_iter()
    .flatten()
    .min()
    .unwrap_or(u32::MAX)
}

/// "[`source`] deals `amount` damage to [`permanent`]. If excess damage would be dealt to that creature this way, instead that damage
/// is dealt to that creature's controller" (CR 120.4a): both parts are one damage event. How much excess damage there would have been
/// comes back, for "and you ...", whatever is prevented or replaced afterwards. Megatron, Destructive Force and Ram
/// Through print it.
pub fn damage_with_excess_to_its_controller(g: &mut dyn Game, source: ObjectId, permanent: ObjectId, amount: u32) -> u32 {
    let kept = amount.min(damage_without_excess(g, source, permanent));
    let excess = amount - kept;
    let controller = g.controller(permanent);
    let parts: Vec<_> = [(source, Target::Object(permanent), kept), (source, Target::Player(controller), excess)].into_iter().filter(|p| p.2 > 0).collect();
    g.damage_together(&parts);
    excess
}

#[cfg(test)]
mod tests {
    use super::lethal_damage;

    /// Damage already marked counts, a creature past its toughness takes nothing more, and deathtouch makes 1 lethal (CR 120.4a).
    #[test]
    fn lethal_damage_is_what_is_left_of_toughness_and_one_from_deathtouch() {
        assert_eq!(lethal_damage(5, 0, false), 5);
        assert_eq!(lethal_damage(5, 2, false), 3);
        assert_eq!(lethal_damage(2, 3, false), 0);
        assert_eq!(lethal_damage(-1, 0, false), 0);
        assert_eq!(lethal_damage(5, 2, true), 1);
        assert_eq!(lethal_damage(2, 2, true), 0);
    }
}
