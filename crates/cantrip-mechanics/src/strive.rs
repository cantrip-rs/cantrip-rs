//! "This spell costs [cost] more to cast for each target beyond the first" (CR 601.2f): what the ability word strive names (CR
//! 207.2c), and what a few cards print without it.

use cantrip_api::*;

/// "This spell costs [cost] more to cast for each target beyond the first" (CR 601.2f), for a card's `own_cost_changes`: `cost` once
/// for every target but one of `targets`, the ones announced (CR 601.2c), so zero targets or one costs nothing more. An increase of
/// the total cost, coloured mana and all: reductions come after it, a spell cast without paying its mana cost owes it, and a copy, which
/// is not cast, does not. The spell's mana value is its mana cost's alone (CR 202.3). It counts the targets and asks nothing about
/// them, so the search for a way to pay tries each number of targets once, not each set (`cast::payable`). Twinflame and the other
/// strive cards print it, and Fireball and Officious Interrogation without the ability word.
pub fn more_for_each_target_beyond_the_first(targets: &[Target], cost: ManaCost) -> CostDelta {
    let chosen = targets.iter().filter(|&&t| t != Target::None).count();
    CostDelta::more_mana(cost.times(count_u32(chosen.saturating_sub(1))).expect("a cost for each target has no {X} or hybrid Phyrexian symbol"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strive_counts_the_announced_targets_beyond_the_first() {
        let cost = mana("{2}{R}");
        let of = |targets: &[Target]| more_for_each_target_beyond_the_first(targets, cost);
        let (a, b, c) = (Target::Object(ObjectId(1)), Target::Object(ObjectId(2)), Target::Object(ObjectId(3)));
        assert_eq!(of(&[]), CostDelta::NONE);
        assert_eq!(of(&[a]), CostDelta::NONE);
        assert_eq!(of(&[a, b]), CostDelta::more_mana(cost));
        assert_eq!(of(&[a, b, c]), CostDelta::more_mana(mana("{4}{R}{R}")));
        assert_eq!(of(&[a, Target::None, Target::None]), CostDelta::NONE, "an empty slot is no target");
    }
}
