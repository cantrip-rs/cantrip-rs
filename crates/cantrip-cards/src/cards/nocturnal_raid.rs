use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Black creatures get +2/+0 until end of turn" (CR 611.2c): the creatures that are black as the spell resolves, whoever controls them,
/// none that enter later. The color is read through the words of this card's text (CR 612.2).
fn black_creatures_get_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let black = g.words(item.object).color(Color::Black);
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).colors.has(black), 2, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], black_creatures_get_plus_two), ..oracle::NOCTURNAL_RAID };
