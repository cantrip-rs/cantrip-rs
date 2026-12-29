use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you control an artifact creature." (CR 601.2f, 118.7a): judged as the cost is determined, for
/// the player casting it; generic mana only, and once however many they control.
fn less_if_you_control_an_artifact_creature(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let controls = q.permanents_of(player).into_iter().any(|id| q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature));
    if controls { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Return target nonland permanent to its owner's hand." (CR 400.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::return_first_target_to_hand),
    own_cost_changes: &[less_if_you_control_an_artifact_creature],
    ..oracle::MACHINE_OVER_MATTER
};
