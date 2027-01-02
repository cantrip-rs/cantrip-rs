use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Return it to the battlefield ... at the beginning of their next upkeep" (CR 603.7): the delayed ability is about what
/// the creature became, and waits for the next upkeep of its owner (CR 503.1).
fn set_up_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.object);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(g.obj(item.object).owner) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &cards,
    );
    Ok(())
}

/// "... return it to the battlefield tapped under its owner's control": only if it is still in the graveyard (the ruling); one
/// that left is a new object (CR 400.7, 603.7c).
fn return_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entering: Vec<(ObjectId, PlayerId, bool)> = g
        .event_objects(item)
        .iter()
        .copied()
        .filter(|&card| is_live(g, card) && g.obj(card).zone.is(ZoneKind::Graveyard))
        .map(|card| (card, g.obj(card).owner, true))
        .collect();
    g.put_all_onto_battlefield_as(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        set_up_return,
        "When this creature dies, return it to the battlefield tapped under its owner's control at the beginning of their next upkeep.",
    )],
    delayed: &[delayed_trigger(return_tapped, "Return it to the battlefield tapped under its owner's control.")],
    ..oracle::PHYTOTITAN
};
