use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Foundry Helix deals 4 damage to any target. If the sacrificed permanent was an artifact, you gain 4 life." (CR 120.3, 608.2h):
/// the sacrificed permanent is the one paid for the additional cost, read as it last was on the battlefield.
fn helix(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    if g.target_legal(item, 0) {
        g.damage(item.object, item.target(0), 4);
    }
    if sacrificed.is_some_and(|id| g.chars(id).is(CardType::Artifact)) {
        g.end_sentence();
        effects::gain_life(g, item, 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], helix),
    // As an additional cost to cast this spell, sacrifice a permanent (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::any)),
    ..oracle::FOUNDRY_HELIX
};
