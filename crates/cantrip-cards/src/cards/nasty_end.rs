use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Draw two cards. If the sacrificed creature was legendary, draw three cards instead." (CR 121.1, 205.4a, 608.2h): the creature
/// the additional cost sacrificed, as it last existed on the battlefield.
fn draw_two_or_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legendary = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next().is_some_and(|creature| g.chars(creature).supertypes.legendary);
    g.draw(item.controller, if legendary { 3 } else { 2 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two_or_three),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::NASTY_END
};
