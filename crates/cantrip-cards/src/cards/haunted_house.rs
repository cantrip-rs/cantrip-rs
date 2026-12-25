use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, targets};
use cantrip_oracle as oracle;

/// "Visit — Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of
/// your next end step." The card is put onto the battlefield under the visitor's control and gains haste (CR 702.10). The
/// delayed trigger is for the visitor's next end step, so it is the end step of this turn when the visit is on the player's
/// own turn; a card that did not come back onto the battlefield is left alone.
fn return_it_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = item.controller;
    let creature = g.put_onto_battlefield(card, controller, false)?;
    if g.is_on_battlefield(creature) {
        effects::gain_haste(g, item.object, creature);
        g.delayed_trigger(
            DelayedWhen::Step { step: Step::End, on_turn_of: Some(controller) },
            item.object,
            controller,
            AbilityRef::delayed(item.ability.card, 0),
            Target::Object(creature),
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        return_it_with_haste,
        "Visit — Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next end step.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(cantrip_mechanics::delayed::exile_subject, "Exile it at the beginning of your next end step.")],
    ..oracle::HAUNTED_HOUSE
};
