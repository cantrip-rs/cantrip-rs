use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// Mode 0: counter the target, then its controller draws a card. The draw is a separate instruction (CR 701.5) and
/// still happens when the spell can't be countered; the controller is read before the counter.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(controller) = cantrip_mechanics::counter_target_spell_or_ability(g, item, 0) else { return Ok(()) };
    g.draw(controller, 1);
    Ok(())
}

/// Mode 1: destroy the target, then its controller draws a card (still drawn when it is indestructible, CR 701.7b).
fn destroy_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = cantrip_mechanics::targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.destroy(permanent);
    g.draw(controller, 1);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(counter_and_draw, "Counter target spell, activated ability, or triggered ability. Its controller draws a card.")
        .targets(&[targets::SPELL_OR_ABILITY]),
    mode(destroy_and_draw, "Destroy another target creature or planeswalker. Its controller draws a card.")
        .targets(&[targets::ANOTHER_CREATURE_OR_PLANESWALKER]),
])
.choose(0, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(THIS_ENTERS, &MODAL, "When Ertai Resurrected enters, choose up to one \u{2014} Counter target spell, activated ability, or triggered ability. Its controller draws a card; or destroy another target creature or planeswalker. Its controller draws a card.")],
    ..oracle::ERTAI_RESURRECTED
};
