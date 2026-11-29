use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller may draw up to two cards at the beginning of the next turn's upkeep. You draw a
/// card at the beginning of the next turn's upkeep." (CR 701.6, 603.7): "its controller" is the player who controlled the
/// spell on the stack, read before it is countered (CR 608.2h). Both delayed abilities are set up whether or not the spell
/// could be countered, and both are this spell's controller's (CR 603.7d); a target no longer legal makes nothing (CR
/// 608.2b).
fn counter_and_set_up_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    let upkeep = DelayedWhen::StepOfNextTurn { step: Step::Upkeep, of: None };
    g.delayed_trigger(upkeep, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Player(its_controller));
    g.end_sentence();
    g.delayed_trigger(upkeep, item.object, item.controller, AbilityRef::delayed(item.ability.card, 1), Target::None);
    Ok(())
}

/// "Its controller may draw up to two cards": the countered spell's controller, the player the ability is about, chooses
/// how many as it resolves (its ruling), if still in the game (CR 800.4a).
fn its_controller_may_draw_up_to_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if !g.state().in_game(player) {
        return Ok(());
    }
    let n = effects::how_many_to_draw_up_to(g, player, item.object, 2)?;
    g.draw(player, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_set_up_draws),
    delayed: &[
        delayed_trigger(
            its_controller_may_draw_up_to_two,
            "Its controller may draw up to two cards at the beginning of the next turn's upkeep.",
        ),
        delayed_trigger(|g, item| effects::draw(g, item, 1), "You draw a card at the beginning of the next turn's upkeep."),
    ],
    ..oracle::ARCANE_DENIAL
};
