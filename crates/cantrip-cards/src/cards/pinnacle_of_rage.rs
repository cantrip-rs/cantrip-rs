use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Pinnacle of Rage deals 3 damage to each of two targets." One slot of exactly two targets (CR 115.1a,
/// 601.2c), so the same one can't be chosen twice (CR 115.3); each one still legal as the spell resolves is dealt 3 (CR 608.2b).
fn pinnacle_of_rage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(2, 2)], pinnacle_of_rage),
    ..oracle::PINNACLE_OF_RAGE
};
