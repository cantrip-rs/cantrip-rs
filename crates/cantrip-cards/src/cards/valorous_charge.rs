use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "White creatures get +2/+0 until end of turn" (CR 611.2c): the creatures that are white as the spell resolves, whoever controls them,
/// none that enter later. The color is read through the words of this card's text (CR 612.2).
fn white_creatures_get_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).colors.has(white), 2, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], white_creatures_get_plus_two), ..oracle::VALOROUS_CHARGE };
