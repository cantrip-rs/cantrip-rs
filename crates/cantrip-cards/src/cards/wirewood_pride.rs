use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield" (CR 608.2h, 611.2a): every
/// player's Elves, a noncreature one too (CR 308.2), counted once as this resolves; "Elf" is read through this spell's words (CR
/// 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let x = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(elf)).count() as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::WIREWOOD_PRIDE };
