use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 2, then draw two cards. You lose 2 life." The scry is done in full before the draw (CR 701.22a, 608.2c); the life loss
/// is part of the spell's effect, not a cost (CR 119.3), and happens even if the library ran out under the draw (CR 121.4).
fn scry_two_draw_two_lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_two(g, item)?;
    effects::draw(g, item, 2)?;
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], scry_two_draw_two_lose_two), ..oracle::DEMONS_DUE };
