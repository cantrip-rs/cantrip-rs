use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Swelter deals 2 damage to each of two target creatures." One slot of exactly two target creatures (CR 115.1a,
/// 601.2c), so the same one can't be chosen twice (CR 115.3); each one still legal as the spell resolves is dealt 2 (CR 608.2b).
fn swelter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], swelter),
    ..oracle::SWELTER
};
