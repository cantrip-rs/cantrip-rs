use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Another target creature, planeswalker, or battle" (CR 115.1, 115.3): not the one the spell already targets.
fn another_creature_planeswalker_or_battle(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_PLANESWALKER_OR_BATTLE.filter)(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Target creature you control deals damage equal to its power to another target creature, planeswalker, or battle." (CR 120.3,
/// 608.2b): nothing is dealt if either target is illegal as it resolves (the ruling, 2023-04-14).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, target(another_creature_planeswalker_or_battle)], fight::first_target_bites_second),
    ..oracle::COSMIC_HUNGER
};
