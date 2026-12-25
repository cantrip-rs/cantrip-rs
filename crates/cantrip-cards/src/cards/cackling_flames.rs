use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, damage_target, targets};
use cantrip_oracle as oracle;

/// "Cackling Flames deals 3 damage to any target. Hellbent — Cackling Flames deals 5 damage instead if you have no cards
/// in hand" (CR 402.1, 608.2c): the hand is read as the spell resolves, the spell itself already gone from it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if cards_in_hand(g, item.controller) == 0 { 5 } else { 3 };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::CACKLING_FLAMES };
