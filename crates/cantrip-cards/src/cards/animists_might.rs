use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if it targets a legendary creature you control." (CR 601.2c, 601.2f, 118.7a): judged once
/// the targets are announced; only generic mana is reduced, and the mana value stays 3 (the ruling).
fn less_for_a_legendary_target(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let yours = targets.iter().filter_map(|t| t.object()).any(|id| {
        let chars = q.chars(id);
        q.controller(id) == caster && chars.is(CardType::Creature) && chars.supertypes.legendary
    });
    if yours { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Target creature you control deals damage equal to twice its power to target creature or planeswalker you don't control."
/// (CR 120.3, 609.7, 608.2b): one-sided, both targets judged as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS],
        fight::first_target_bites_second_for_twice_its_power,
    ),
    own_cost_changes: &[less_for_a_legendary_target],
    ..oracle::ANIMISTS_MIGHT
};
