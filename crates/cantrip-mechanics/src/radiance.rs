//! Radiance (CR 207.2c, an ability word): "Radiance — [This does something to] target creature and each other creature that
//! shares a color with it." It has no rules meaning of its own. The one creature is the only target; the others are not targeted,
//! so hexproof, shroud and protection don't keep them out (CR 115.1, 702.11b, 702.16b). Which ones share a color with it is read once,
//! as the effect is applied (CR 608.2h), whoever controls them. Wojek Siren, Cleansing Beam and Leave No Trace (which names
//! enchantments) print it.
//!
//! A card with radiance lists its one target and gives its effect to `affected`, or uses `deals_damage` or `until_end_of_turn`,
//! which do.

use cantrip_api::*;

/// "Target [permanent of `kind`] and each other [permanent of `kind`] that shares a color with it": the first target, then the
/// others in battlefield order. A permanent shares a color with one that has at least one of its colors; a colorless target shares
/// one with nothing (CR 105.2c) and is affected alone. None at all if the target is no longer legal: a spell or ability whose only
/// target is illegal does nothing (CR 608.2b). Rally the Righteous, Wojek Apothecary and Leave No Trace ask it.
pub fn affected(g: &dyn Game, item: &StackItem, kind: CardType) -> Vec<ObjectId> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Vec::new() };
    let colors = g.chars(target).colors;
    let shares = |id: ObjectId| id != target && g.chars(id).is(kind) && g.chars(id).colors.intersects(colors);
    let others = g.state().battlefield().iter().copied().filter(|&id| shares(id));
    std::iter::once(target).chain(others).collect()
}

/// "[This] deals `n` damage to target creature and each other creature that shares a color with it", all of
/// it at once. The damage really dealt, for "you gain life equal to the damage dealt this way". Wojek Embermage, Cleansing Beam and
/// Brightflame print it.
pub fn deals_damage(g: &mut dyn Game, item: &StackItem, n: u32) -> u32 {
    let hits: Vec<_> = affected(g, item, CardType::Creature).into_iter().map(|id| (item.object, Target::Object(id), n)).collect();
    g.damage_together(&hits).into_iter().sum()
}

/// "Target creature and each other creature that shares a color with it [get or gain something] until end of turn" (CR 611.2a): one
/// instruction on the creatures that share a color as it resolves, and none that comes to later (CR 611.2c). Wojek Siren (+1/+1),
/// Surge of Zeal (haste), Incite Hysteria ("This creature can't block.") and Bathe in Light (protection) print it.
pub fn until_end_of_turn(g: &mut dyn Game, item: &StackItem, effect: EffectKind) {
    let creatures = affected(g, item, CardType::Creature);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, effect, Duration::EndOfTurn);
        }
    });
}
