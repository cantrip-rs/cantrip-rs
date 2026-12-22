use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// 3 damage to any target; 5 instead if it was kicked.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, if item.kicked > 0 { 5 } else { 3 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{5}")),
    spell: spell(&[targets::ANY], effect),
    ..oracle::ROIL_ERUPTION
};
