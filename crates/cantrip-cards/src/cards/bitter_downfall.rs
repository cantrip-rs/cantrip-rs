use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if it targets a creature that was dealt damage this turn." (CR 601.2f, 118.7a, 120.2):
/// judged once the target is announced, as the total cost is determined; generic mana only.
fn less_if_the_target_was_damaged(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let damaged = targets.iter().filter_map(|t| t.object()).any(|c| history::was_dealt_damage_this_turn(q.history(), c));
    if damaged { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Destroy target creature. Its controller loses 2 life." (CR 701.8, 119.3, 608.2h): the life is lost whether or not the
/// creature was destroyed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_and_its_controller_loses::<2>),
    own_cost_changes: &[less_if_the_target_was_damaged],
    ..oracle::BITTER_DOWNFALL
};
