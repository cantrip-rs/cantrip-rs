use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. Its controller creates a Treasure token." (CR 406.1, 111.10a, 608.2h): the Treasure goes to
/// the player who controlled the permanent as it resolved, whoever cast the spell.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    effects::exile_first_target(g, item)?;
    tokens::create_treasure(g, controller)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONLAND_PERMANENT], effect), ..oracle::BUY_YOUR_SILENCE };

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
