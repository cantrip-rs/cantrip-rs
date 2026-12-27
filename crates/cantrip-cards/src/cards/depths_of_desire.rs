use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Create a Treasure token." (CR 400.3, 111.10a): with its target gone the spell
/// does nothing (CR 608.2b), so no Treasure is made.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    tokens::create_a_treasure(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::DEPTHS_OF_DESIRE };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
