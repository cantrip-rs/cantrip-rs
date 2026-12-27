use cantrip_api::*;
use cantrip_mechanics::{damage_target, flashback, targets};
use cantrip_oracle as oracle;

/// A planeswalker, among whose loyalty counters the flashback removes X. Only the caster's own permanents pay a cost (CR 118.3).
fn planeswalker(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Planeswalker)
}

/// "Light Up the Night deals X damage to any target. It deals X plus 1 damage instead if that target is a creature or planeswalker."
/// What the target is is judged as the spell resolves (CR 608.2h); a player or a battle takes X.
fn light_up_the_night(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let more = targets::object(g, item, 0).is_some_and(|id| g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker));
    damage_target(g, item, 0, u32::from(item.x) + u32::from(more));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], light_up_the_night),
    // The X of the flashback is the counters removed for it, one or more: "If you cast this spell this way, X can't be 0."
    ways: &[flashback::way(
        cost("{3}{R}").and(remove_one_or_more_kind_counters_among(CounterKind::Loyalty, planeswalker)),
        "Flashback\u{2014}{3}{R}, Remove X loyalty counters from among planeswalkers you control. If you cast this spell this way, X can't be 0.",
    )],
    ..oracle::LIGHT_UP_THE_NIGHT
};
