use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, damage_target, targets};
use cantrip_oracle as oracle;

/// "Ultimate Alliance deals damage equal to the number of creatures you control to target creature." (CR 608.2h, 120.8): counted
/// as it resolves, and none with no creature.
fn alliance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = creatures_you_control(g, item.controller) as u32;
    damage_target(g, item, 0, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], alliance),
    ..oracle::ULTIMATE_ALLIANCE
};
