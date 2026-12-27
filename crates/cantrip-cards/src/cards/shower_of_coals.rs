use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets, threshold};
use cantrip_oracle as oracle;

/// "Shower of Coals deals 2 damage to each of up to three targets. Threshold — Shower of Coals deals 4 damage to each of those
/// permanents and/or players instead if there are seven or more cards in your graveyard." (CR 120.3, 608.2c): the threshold is read as
/// the spell resolves, and every target still legal is dealt the same amount (CR 608.2b).
fn shower(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if threshold(g, item.controller) { 4 } else { 2 };
    damage_each_target(g, item, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, 3)], shower),
    ..oracle::SHOWER_OF_COALS
};
