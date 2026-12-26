use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "During your turn, ... equip abilities you activate cost {1} less to activate." (CR 601.2f, 702.6): every equip ability Nahiri's
/// controller activates while it is their turn, whichever Equipment has it.
fn your_equips_cost_one_less_during_your_turn(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    let yours = player == q.controller(source) && q.state().turn.active == player;
    if yours && q.activated_ability(ability).is_some_and(|d| d.equip) { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_during_your_turn,
        statics::have_first_strike,
        "During your turn, creatures you control have first strike and equip abilities you activate cost {1} less to activate.",
    )],
    cost_changes: &[your_equips_cost_one_less_during_your_turn],
    abilities: &[ability(loyalty_minus_x(), effects::damage_first_target_x, "\u{2212}X: Nahiri deals X damage to target tapped creature.")
        .targets(&[targets::TAPPED_CREATURE])],
    ..oracle::NAHIRI_STORM_OF_STONE
};
