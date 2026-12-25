use cantrip_api::*;
use cantrip_mechanics::rampage::this_becomes_blocked;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, it deals 2 damage to each attacking creature and each blocking creature" (CR 509.3c,
/// 120.3): every attacking creature and every blocking creature on the battlefield as the trigger resolves takes 2 damage, all at once.
fn two_to_each_attacking_and_blocking_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && (g.is_attacking(id) || g.is_blocking(id)))
        .map(|id| (item.object, Target::Object(id), 2))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, this_becomes_blocked),
        two_to_each_attacking_and_blocking_creature,
        "Whenever this creature becomes blocked, it deals 2 damage to each attacking creature and each blocking creature.",
    )],
    ..oracle::GOBLIN_SWINE_RIDER
};
