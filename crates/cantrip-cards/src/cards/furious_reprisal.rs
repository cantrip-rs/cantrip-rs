use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Furious Reprisal deals 2 damage to each of two targets." One slot of exactly two targets (CR 115.1a,
/// 601.2c), so the same one can't be chosen twice (CR 115.3); each one still legal as the spell resolves is dealt 2 (CR 608.2b).
fn furious_reprisal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(2, 2)], furious_reprisal),
    ..oracle::FURIOUS_REPRISAL
};
