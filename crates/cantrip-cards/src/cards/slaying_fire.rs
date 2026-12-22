use cantrip_api::*;
use cantrip_mechanics::{damage_target, spent, targets};
use cantrip_oracle as oracle;

/// "Slaying Fire deals 3 damage to any target." and "Adamant — If at least three red mana was spent to cast this spell, it deals 4 damage
/// instead." (CR 120.3, 207.2c): one deal of damage, of 4 with three red mana spent on it (`spent::three`).
fn deal_three_or_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if spent::three::<{ Mana::R as u8 }>(g, item.object) { 4 } else { 3 };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], deal_three_or_four), ..oracle::SLAYING_FIRE };
