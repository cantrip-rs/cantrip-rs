use cantrip_api::*;
use cantrip_oracle as oracle;

/// The nonland permanents on the battlefield, whoever controls them.
fn nonland_permanents(q: &dyn Query) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| !q.chars(id).is(CardType::Land)).collect()
}

/// "This spell costs {3} less to cast if there are ten or more nonland permanents on the battlefield." (CR 601.2f, 118.7a):
/// counted as the total cost is determined; generic mana only.
fn less_with_ten_permanents(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if nonland_permanents(q).len() >= 10 { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Destroy all nonland permanents." (CR 701.8a): at once.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let all = nonland_permanents(g);
    g.destroy_all(&all);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    own_cost_changes: &[less_with_ten_permanents],
    ..oracle::HOUR_OF_REVELATION
};
