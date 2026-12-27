use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature. Create two Treasure tokens." (CR 701.8a, 111.10a): with its target gone the spell does nothing
/// (CR 608.2b), so no Treasure is made.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    tokens::create_two_treasures(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CONTRACT_KILLING };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
