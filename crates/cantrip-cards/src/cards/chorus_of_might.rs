use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, pump, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +1/+1 for each creature you control and gains trample." One instruction: the number of
/// creatures you control is counted once, as the spell resolves (CR 608.2h), the target among them only if you control it;
/// creatures that come later change nothing. Nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let count = creatures_you_control(g, item.controller) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, count, count);
        trample_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CHORUS_OF_MIGHT };
