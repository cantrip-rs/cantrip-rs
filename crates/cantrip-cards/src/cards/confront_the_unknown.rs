use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump, targets, tokens};
use cantrip_oracle as oracle;

/// "Investigate, then target creature gets +1/+1 until end of turn for each Clue you control." (CR 701.16a, 608.2b, 611.2a): with the
/// target illegal the spell does nothing at all (CR 608.2b), so no Clue is made. Otherwise the investigation happens first and the Clues
/// are counted after it, so the Clue just made is among them.
fn investigate_then_pump_for_each_clue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    tokens::investigate(g, item.controller)?;
    let clues = permanents_with_subtype_you_control(g, item.controller, Subtype::Clue) as i32;
    pump(g, item.object, creature, clues, clues);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], investigate_then_pump_for_each_clue), ..oracle::CONFRONT_THE_UNKNOWN };

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
