use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Improvised Weaponry deals 2 damage to any target. Create a Treasure token." (CR 120.3, 111.10a): with its only target gone
/// the spell does nothing (CR 608.2b), so no Treasure is made.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<2>(g, item)?;
    tokens::create_a_treasure(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::IMPROVISED_WEAPONRY };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
