use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_BLOCKS};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks, it gets +1/+1 until end of turn for each creature it's blocking" (CR 611.2a): the creatures
/// it is blocking are counted as the trigger resolves (CR 608.2h), not as it was declared.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.creatures_blocked_by(item.object).len() as i32;
    pump(g, item.object, item.object, count, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        block_allowance(u32::MAX, "This creature can block any number of creatures."),
        triggered(THIS_BLOCKS, grow, "Whenever this creature blocks, it gets +1/+1 until end of turn for each creature it's blocking."),
    ],
    ..oracle::GUARDIAN_OF_THE_GATELESS
};
