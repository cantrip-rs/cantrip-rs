use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, draw a card if your life total is greater than your starting life total. Otherwise, you gain 2
/// life." (CR 603.2, 608.2c): the controller's life total is read as the ability resolves, and a life total equal to the starting
/// one is not greater, so it gains 2 life (CR 103.4, 119.3).
fn draw_if_above_starting_life_else_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if statics::player_life_above_starting_life(g.state(), item.controller) > 0 {
        g.draw(item.controller, 1);
        Ok(())
    } else {
        effects::gain_life(g, item, 2)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        draw_if_above_starting_life_else_gain_two,
        "At the beginning of your end step, draw a card if your life total is greater than your starting life total. Otherwise, you gain 2 life.",
    )],
    ..oracle::COSMOS_ELIXIR
};
