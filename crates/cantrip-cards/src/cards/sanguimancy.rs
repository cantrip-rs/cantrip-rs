use cantrip_api::*;
use cantrip_mechanics::devotion::devotion;
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life, where X is your devotion to black" (CR 121.1, 119.3, 700.5): X is counted as the
/// spell resolves, from the permanents then on the battlefield (a sorcery on the stack is not one of them), and the draw
/// comes before the life loss (CR 608.2c).
fn draw_and_lose_life_equal_to_devotion_to_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = devotion(g, item.controller, g.words(item.object).color(Color::Black));
    instruction(g, |g| {
        g.draw(item.controller, x);
        g.lose_life(item.controller, x as i32);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_and_lose_life_equal_to_devotion_to_black),
    ..oracle::SANGUIMANCY
};
