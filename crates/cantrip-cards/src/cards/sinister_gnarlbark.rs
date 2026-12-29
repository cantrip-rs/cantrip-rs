use cantrip_api::*;
use cantrip_mechanics::{blight, triggers};
use cantrip_oracle as oracle;

/// "Draw a card and blight 1." (CR 121.1, 701.68a, 608.2c): the card is drawn first, and drawn whether or not a creature
/// is there to blight (CR 701.68b).
fn draw_then_blight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    blight::in_effect(g, item.controller, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        draw_then_blight,
        "At the beginning of your end step, draw a card and blight 1.",
    )],
    ..oracle::SINISTER_GNARLBARK
};
