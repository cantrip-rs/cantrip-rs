use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Desert Sandstorm deals 1 damage to each creature." Every creature on the battlefield as it resolves, all at once.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], damage), ..oracle::DESERT_SANDSTORM };
