use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, ferocious};
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control. Ferocious - You gain 4 life for each creature you control with power 4 or
/// greater." (CR 121.2, 119.3, 207.2c): both counts are the creatures the controller has as each instruction is done, read
/// through the layers (CR 608.2h); the second sentence follows the draw (CR 608.2c), so its count sees what the draw changed
/// (Psychosis Crawler's power), and has no condition of its own - with none, it gains 0. Nothing can happen between them (the
/// ruling). `end_sentence` marks the boundary between the two sentences: no scenario can observe it, but `CANTRIP_VERIFY`
/// requires it, so it stays though a break of it survives.
fn draw_then_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as u32;
    g.draw(item.controller, creatures);
    g.end_sentence();
    let big = ferocious::count(g, item.controller) as i32;
    g.gain_life(item.controller, 4 * big);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_then_gain_life), ..oracle::SHAMANIC_REVELATION };
