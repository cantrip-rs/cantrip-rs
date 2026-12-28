use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if there are ten or more nonland permanents on the battlefield." (CR 601.2f, 118.7a):
/// counted as the total cost is determined; generic mana only.
fn less_with_ten_permanents(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let nonland = q.state().battlefield().iter().filter(|&&id| !q.chars(id).is(CardType::Land)).count();
    if nonland >= 10 { CostDelta::less(3) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_permanents_not_of_type::<{ CardType::Land as u8 }>),
    own_cost_changes: &[less_with_ten_permanents],
    ..oracle::HOUR_OF_REVELATION
};
