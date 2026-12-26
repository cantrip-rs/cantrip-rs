use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, face-down spells you cast this turn cost {1} less to cast" (CR 611.2c, 601.2f): the effect is
/// made for the player and lasts the turn whether or not the Maskmaker stays on the battlefield.
fn face_down_spells_cost_one_less_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    Ok(())
}

/// Only a spell cast face down (`cost_reduction::face_down_spell`): a face-up one, or an ability, is not changed. The generic
/// part only: a reduction never takes off a colored symbol (CR 118.7a).
fn face_down_spells_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if cost_reduction::face_down_spell(q, costed).is_some() { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        face_down_spells_cost_one_less_this_turn,
        "Whenever this creature attacks, face-down spells you cast this turn cost {1} less to cast.",
    )],
    lasting_cost_changes: &[LastingCostChange { text: "Face-down spells you cast this turn cost {1} less to cast.", change: face_down_spells_less, next: None }],
    ..oracle::GOBLIN_MASKMAKER
};
