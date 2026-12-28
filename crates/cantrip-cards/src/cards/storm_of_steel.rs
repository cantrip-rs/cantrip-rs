use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Storm of Steel deals 2 damage to each of one or two targets." One slot of one or two targets (CR 115.1a, 601.2c); each target still
/// legal as the spell resolves is dealt 2 (CR 608.2b). Prismari Charm prints the same one-or-two slot.
fn storm_of_steel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(1, 2)], storm_of_steel),
    ..oracle::STORM_OF_STEEL
};
