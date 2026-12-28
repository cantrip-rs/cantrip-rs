use cantrip_api::*;
use cantrip_mechanics::creatures_you_control;
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control." (CR 121.1, 608.2h): the creatures the controller has are counted as the spell
/// resolves, read through the layers.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as u32;
    g.draw(item.controller, creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::COLLECTIVE_UNCONSCIOUS };
