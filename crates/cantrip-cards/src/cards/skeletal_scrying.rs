use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life" (CR 107.3a, 608.2c): the X announced for {X} also sets the number of cards
/// exiled as an additional cost (CR 601.2b), so one `item.x` serves both halves.
fn draw_x_and_lose_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.x as u32)?;
    g.lose_life(item.controller, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, exile X cards from your graveyard": the same X as {X} (CR 107.3a).
    additional_cost: Some(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::any)),
    spell: spell(&[], draw_x_and_lose_x),
    ..oracle::SKELETAL_SCRYING
};
