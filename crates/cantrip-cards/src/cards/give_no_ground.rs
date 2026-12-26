use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+6 until end of turn and can block any number of creatures this turn." (CR 611.2a, 509.1a): one instruction.
/// The second half is a rule about the creature, not an ability it gains, and lifts no restriction on what it may block.
fn pump_and_block_any_number(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        pump(g, item.object, creature, 2, 6);
        g.add_effect(item.object, creature, EffectKind::BlockCapacity(BlockCapacity::AnyNumber), Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_block_any_number), ..oracle::GIVE_NO_GROUND };
