use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life, you get that many {E}." (CR 119.3, 107.14): the life gained in that event (`data[0]`).
fn get_that_much_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, item.data[0] as i32);
    Ok(())
}

/// "Draw X cards." (CR 107.3, 121.1): X is the energy paid.
fn draw_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, get_that_much_energy, "Whenever you gain life, you get that many {E} (energy counters)."),
        ability(cost("{W}{U}{U}, {T}").and(pay_x_energy()), draw_x, "{W}{U}{U}, {T}, Pay X {E}: Draw X cards."),
    ],
    ..oracle::SPHINX_OF_THE_REVELATION
};
