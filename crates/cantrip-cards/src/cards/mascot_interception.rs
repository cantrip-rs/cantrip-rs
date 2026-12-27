use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if it targets a creature token." (CR 601.2f, 118.7a, 111.1): judged once the target is announced,
/// as the total cost is determined; generic mana only.
fn less_if_it_targets_a_creature_token(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    if targets.iter().filter_map(|t| t.object()).any(|c| q.obj(c).token) { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains haste until end of turn." (CR 613.1b,
/// 611.2a, 613.4c, 702.10): the pump and the haste are one instruction. Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_pump_and_haste_until_end_of_turn::<2>),
    own_cost_changes: &[less_if_it_targets_a_creature_token],
    ..oracle::MASCOT_INTERCEPTION
};
