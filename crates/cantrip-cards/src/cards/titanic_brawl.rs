use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if it targets a creature you control with a +1/+1 counter on it." (CR 601.2f, 118.7a): judged of
/// the targets announced, as the total cost is determined; generic mana only.
fn less_with_a_counter(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let countered = targets.iter().filter_map(|t| t.object()).any(|c| q.controller(c) == player && q.obj(c).counters(CounterKind::PlusOne) > 0);
    if countered { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Target creature you control fights target creature you don't control" (CR 701.14a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], fight::first_target_fights_second),
    own_cost_changes: &[less_with_a_counter],
    ..oracle::TITANIC_BRAWL
};
