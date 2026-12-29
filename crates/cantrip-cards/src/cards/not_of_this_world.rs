use cantrip_api::*;
use cantrip_mechanics::{counter_target_spell_or_ability, targets};
use cantrip_oracle as oracle;

/// "Spell or ability that targets a permanent you control" (CR 115.1, 115.9b): one of its targets, as they are now, is a
/// permanent the caster controls.
fn spell_or_ability_that_targets_your_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_or_ability_with_a_target(q, t, |target| targets::permanent_you_control_filter(q, asker, target))
}

/// "This spell costs {7} less to cast if it targets a spell or ability that targets a creature you control with power 7 or
/// greater" (CR 601.2c, 601.2f, 118.7a): judged once the target is announced, on who controls that spell's or ability's
/// targets and their power now; generic mana only.
fn less_if_it_protects_a_big_creature(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let big = |target: Target| {
        matches!(target, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == player
            && q.chars(id).is(CardType::Creature) && q.chars(id).power.unwrap_or(0) >= 7)
    };
    if targets.iter().any(|&t| targets::spell_or_ability_with_a_target(q, t, big)) {
        CostDelta::less(7)
    } else {
        CostDelta::NONE
    }
}

/// "Counter target spell or ability" (CR 701.6, 608.2b).
fn counter_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_spell_or_ability(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_or_ability_that_targets_your_permanent)], counter_spell_or_ability),
    own_cost_changes: &[less_if_it_protects_a_big_creature],
    ..oracle::NOT_OF_THIS_WORLD
};
