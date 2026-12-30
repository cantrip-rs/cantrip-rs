use cantrip_api::*;
use cantrip_mechanics::creature_types_among;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature type among creatures you control. This effect can't reduce the amount of mana
/// this spell costs by more than {5}." (CR 601.2f, 205.3m): each type once, however many creatures have it.
fn less_for_each_creature_type(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let creatures: Vec<ObjectId> = q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).collect();
    CostDelta::less(creature_types_among(q, &creatures).min(5) as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_creature_type],
    ..oracle::VALIANT_CHANGELING
};
