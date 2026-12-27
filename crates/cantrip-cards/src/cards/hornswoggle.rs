use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target creature spell. You create a Treasure token." (CR 701.6a, 111.10a): if the spell is gone as Hornswoggle
/// resolves, the whole spell does nothing (CR 608.2b), so no Treasure is made.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    tokens::create_a_treasure(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], effect), ..oracle::HORNSWOGGLE };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
