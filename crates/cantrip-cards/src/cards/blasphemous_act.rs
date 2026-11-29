use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature on the battlefield." (CR 601.2f, 118.7a): counted as the cost
/// is determined, every creature every player controls.
fn less_per_creature_on_the_battlefield(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let creatures = q.state().battlefield().iter().filter(|&&id| q.chars(id).is(CardType::Creature)).count();
    CostDelta::less(creatures as u32)
}

/// "Blasphemous Act deals 13 damage to each creature." Every creature on the battlefield as it resolves, all at once.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 13);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_per_creature_on_the_battlefield],
    spell: spell(&[], damage),
    ..oracle::BLASPHEMOUS_ACT
};
