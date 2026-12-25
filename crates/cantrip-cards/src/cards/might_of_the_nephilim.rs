use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn for each of its colors." The colors are counted as the spell resolves (CR 608.2h,
/// 611.2a); a colorless creature gets nothing, and nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = Color::ALL.into_iter().filter(|&color| g.chars(creature).colors.has(color)).count() as i32;
    pump(g, item.object, creature, 2 * colors, 2 * colors);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::MIGHT_OF_THE_NEPHILIM };
