use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, pump, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gains trample and gets +X/+X, where X is the number of attacking creatures." One instruction;
/// the attacking creatures are counted as the spell resolves (CR 608.2h), whoever controls them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = attacking_creatures(g) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
        trample_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::STRENGTH_IN_NUMBERS };
