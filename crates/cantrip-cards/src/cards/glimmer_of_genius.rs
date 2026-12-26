use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 2, then draw two cards. You get {E}{E} (two energy counters)." The scry is done in full before the draw
/// (CR 701.22a, 608.2c), and the energy is got after the draw (CR 107.14).
fn scry_draw_two_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_two(g, item)?;
    effects::draw(g, item, 2)?;
    g.change_energy(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], scry_draw_two_and_energy),
    ..oracle::GLIMMER_OF_GENIUS
};
