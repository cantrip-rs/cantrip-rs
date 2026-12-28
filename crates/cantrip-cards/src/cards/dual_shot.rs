use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Dual Shot deals 1 damage to each of up to two target creatures." One slot of up to two creatures (CR 115.1a, 601.2c); each one still
/// legal as the spell resolves is dealt 1 (CR 608.2b).
fn dual_shot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(2, targets::CREATURE.filter)], dual_shot),
    ..oracle::DUAL_SHOT
};
