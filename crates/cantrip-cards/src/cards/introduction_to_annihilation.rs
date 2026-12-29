use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. Its controller draws a card." The controller is taken before the exile, since the
/// permanent leaves the battlefield and the controller of a card in exile is no longer its controller.
fn exile_then_its_controller_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.obj(permanent).controller;
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    g.draw(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], exile_then_its_controller_draws),
    ..oracle::INTRODUCTION_TO_ANNIHILATION
};
