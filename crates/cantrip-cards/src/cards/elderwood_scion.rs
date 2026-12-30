use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Spells you cast that target this creature cost {2} less to cast" (CR 601.2f): a spell its controller casts, with this
/// creature among its targets as the total cost is determined (CR 601.2c). Once per spell, however many times it targets it; only
/// generic mana is reduced (CR 118.7a).
fn less_if_you_cast_a_spell_targeting_it(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    if matches!(costed, Costed::Spell(_)) && player == q.controller(source) && targets.contains(&Target::Object(source)) {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[less_if_you_cast_a_spell_targeting_it, cost_reduction::spells_your_opponents_cast_that_target_this_cost_more::<2>],
    ..oracle::ELDERWOOD_SCION
};
