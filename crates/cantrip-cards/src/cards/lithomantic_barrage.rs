use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Deals 1 damage to target creature or planeswalker. It deals 5 damage instead if that target is white and/or blue."
/// (CR 608.2c, 608.2h): the target's colors are read as this resolves, and it is dealt damage once. The words follow this
/// spell's text (CR 612.2).
fn barrage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let white = g.words(item.object).color(Color::White);
    let blue = g.words(item.object).color(Color::Blue);
    let colors = g.chars(target).colors;
    let amount = if colors.has(white) || colors.has(blue) { 5 } else { 1 };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], barrage), ..oracle::LITHOMANTIC_BARRAGE };
