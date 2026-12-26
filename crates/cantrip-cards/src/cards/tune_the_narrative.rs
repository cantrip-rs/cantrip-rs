use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Draw a card. You get {E}{E} (two energy counters)." The energy is the controller's and stays with them after the spell
/// (CR 107.14, 121.1).
fn draw_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.change_energy(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_and_energy), ..oracle::TUNE_THE_NARRATIVE };
