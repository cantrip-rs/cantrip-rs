use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "White creatures you control get +2/+2 until end of turn" (CR 611.2c): the creatures you control that are white as the spell
/// resolves, none that enter later. The color is read through the words of this card's text (CR 612.2).
fn white_creatures_you_control_get_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let white = g.words(item.object).color(Color::White);
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && q.chars(id).colors.has(white), 2, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], white_creatures_you_control_get_plus_two), ..oracle::GUARDIANS_PLEDGE };
