use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You draw two cards, lose 2 life, and get {E}{E}." (CR 121.1, 119.3, 107.14): the controller draws, loses the life,
/// then gets two energy counters.
fn draw_two_lose_2_life_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.lose_life(item.controller, 2);
    g.change_energy(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two_lose_2_life_and_energy),
    ..oracle::LIVE_FAST
};
