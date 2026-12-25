use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, damage_target, targets};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c): 4 damage instead of 2 while its controller controls three or more artifacts, counted as it resolves
/// (CR 608.2h).
fn blast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if artifacts_you_control(g, item.controller) >= 3 { 4 } else { 2 };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], blast),
    ..oracle::GALVANIC_BLAST
};
