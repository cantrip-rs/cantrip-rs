use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, sunburst};
use cantrip_oracle as oracle;

/// Converge: "Draw X cards, where X is the number of colors of mana spent to cast this spell" (CR 121.1, 207.2c): X is the colors
/// spent (`sunburst::colors_spent`), so a copy, which was not cast, draws none.
///
/// "Then discard two cards" (CR 701.9a, 608.2c): after the draw, the player chooses two cards from their hand and discards them
/// together (all of the hand if it has fewer).
fn draw_x_then_discard_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object) as u32;
    g.draw(item.controller, x);
    discard_chosen(g, item.controller, item.object, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_x_then_discard_two), ..oracle::BRILLIANT_SPECTRUM };
