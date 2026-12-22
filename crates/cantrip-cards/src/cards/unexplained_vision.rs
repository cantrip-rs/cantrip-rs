use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1)
///
/// "Adamant — If at least three blue mana was spent to cast this spell, scry 3." (CR 207.2c, 701.22a): after the draw, so of the cards
/// under those drawn.
fn draw_three_then_scry_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    if spent::three::<{ Mana::U as u8 }>(g, item.object) {
        effects::scry(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_three_then_scry_three), ..oracle::UNEXPLAINED_VISION };
