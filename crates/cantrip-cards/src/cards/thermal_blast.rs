use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Thermal Blast deals 3 damage to target creature. Threshold — Thermal Blast deals 5 damage instead if there are seven or more
/// cards in your graveyard." (CR 120.3, 608.2c): the threshold is read as the spell resolves, and the amount is fixed then.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount: u32 = if cantrip_mechanics::threshold(g, item.controller) { 5 } else { 3 };
    cantrip_mechanics::damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::THERMAL_BLAST };
