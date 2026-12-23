use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "It deals 2 damage to each creature" (CR 120.3): every creature on the battlefield as the ability resolves, all at once.
fn deal_two_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(SACRIFICE_THIS),
        deal_two_to_each_creature,
        "{R}, Sacrifice this creature: It deals 2 damage to each creature.",
    )],
    ..oracle::BLOODFIRE_KAVU
};
