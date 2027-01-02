use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets, total_power_of_creatures_you_control};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the total power of creatures you control" (CR 601.2f, 118.7a): read as the
/// total cost is determined; a creature of negative power takes from the total, and a total below zero is nothing (CR 107.1b).
fn less_by_total_power(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(total_power_of_creatures_you_control(q, player).max(0) as u32)
}

/// "Volcanic Salvo deals 6 damage to each of up to two target creatures and/or planeswalkers" (CR 601.2c, 608.2b, 120.3).
fn six_to_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_total_power],
    spell: spell(&[up_to(2, targets::CREATURE_OR_PLANESWALKER.filter)], six_to_each),
    ..oracle::VOLCANIC_SALVO
};
