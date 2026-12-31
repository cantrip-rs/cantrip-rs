use cantrip_api::*;
use cantrip_mechanics::{effects, your_turn};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each 1 life you gained this turn" (CR 601.2f, 118.7a): read for the caster as the total
/// cost is determined, and only generic mana is reduced, so {R}{W}{B} stays whatever the life gained (the ruling). Mortality Spear
/// reduces the same generic mana, but by a fixed two rather than by the life gained.
fn less_for_each_life_gained_this_turn(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.history().life_gained(caster))
}

/// "Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your turn and only once each turn" (CR 118.3, 122.1,
/// 602.5b): the life is a cost, paid before the ability is put on the stack; the counters go on this permanent (CR 400.7 for one
/// that has left). Snowslope Hunter prints the same turn and once-each-turn limits.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_life_gained_this_turn],
    abilities: &[ability(
        life(5),
        effects::three_plus_one_counters_on_this,
        "Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your turn and only once each turn.",
    )
    .condition(your_turn)
    .once_each_turn()],
    ..oracle::LICIA_SANGUINE_TRIBUNE
};
