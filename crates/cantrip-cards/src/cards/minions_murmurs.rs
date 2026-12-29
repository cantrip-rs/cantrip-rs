use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life, where X is the number of creatures you control." (CR 121.1, 119.3): X is counted as the spell
/// resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = creatures_you_control(g, you) as u32;
    effects::draw(g, item, x)?;
    g.lose_life(you, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MINIONS_MURMURS };
