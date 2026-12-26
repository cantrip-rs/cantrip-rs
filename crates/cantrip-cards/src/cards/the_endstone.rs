use cantrip_api::*;
use cantrip_mechanics::triggers::{YOUR_END_STEP, YOU_PLAY_A_LAND_OR_CAST_A_SPELL};
use cantrip_oracle as oracle;

fn draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    Ok(())
}

/// "Your life total becomes half your starting life total, rounded up" (CR 119.5, 107.1a): gaining or losing the difference.
fn halve_to_starting_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let start = g.state().player(item.controller).starting_life as u32;
    g.set_life_total(item.controller, start.div_ceil(2) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_PLAY_A_LAND_OR_CAST_A_SPELL,
            draw,
            "Whenever you play a land or cast a spell, draw a card.",
        ),
        triggered(
            YOUR_END_STEP,
            halve_to_starting_half,
            "At the beginning of your end step, your life total becomes half your starting life total, rounded up.",
        ),
    ],
    ..oracle::THE_ENDSTONE
};
