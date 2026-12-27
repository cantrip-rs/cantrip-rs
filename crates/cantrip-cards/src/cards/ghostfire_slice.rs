use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if an opponent controls a multicolored permanent" (CR 601.2f, 118.7): judged as the total cost
/// is determined, for the cost of casting it only, on the permanents the opponents control as they are now. A permanent is
/// multicolored when it is two or more colors (CR 105.2b); only generic mana is reduced, and the mana value stays 3. Truck Toss and
/// Lashwhip Predator print the same kind of change, judged on a different count.
fn cheaper_if_an_opponent_controls_a_multicolored_permanent(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let multicolored = q.state().opponents(player).any(|opponent| q.permanents_of(opponent).into_iter().any(|id| q.chars(id).colors.iter().count() >= 2));
    if multicolored { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::ANY], effects::damage_first_target::<4>),
    own_cost_changes: &[cheaper_if_an_opponent_controls_a_multicolored_permanent],
    ..oracle::GHOSTFIRE_SLICE
};
