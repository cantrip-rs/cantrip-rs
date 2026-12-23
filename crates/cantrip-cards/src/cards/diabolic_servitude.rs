use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield." The creature is remembered by this ability (CR 607.2c) for the
/// two linked abilities below; an enchantment that has left by now remembers nothing, and the creature stays.
fn return_target_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if targets::permanent(g, returned) {
        let by = g.linked(item);
        g.remember_chosen_object(by, returned);
    }
    Ok(())
}

/// "When the creature put onto the battlefield with this enchantment dies" (CR 603.10a, 700.4): the creature the linked ability
/// returned, going from the battlefield to a graveyard. One that left any other way is a new object, and this loses track of it (CR 400.7).
fn the_returned_creature_dies(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.state().chosen_object(q.linked_to(asker)) == Some(*old) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Exile it and return this enchantment to its owner's hand": the card is exiled from the graveyard it went to, if it is still there
/// (CR 400.7e), and the enchantment is returned either way, unless it has left the battlefield itself.
fn exile_it_and_return_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(died) = item.subject.object() {
        let cards = g.found_all_after_move(died);
        g.exile_all(&cards);
    }
    effects::return_this_to_hand(g, item)
}

/// "Exile the creature put onto the battlefield with this enchantment" (CR 607.2c): the creature remembered, if it is still on the
/// battlefield.
fn exile_the_returned_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    let creature: Vec<ObjectId> = g.state().chosen_object(by).filter(|&id| targets::permanent(g, id)).into_iter().collect();
    g.exile_all(&creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, return_target_creature_card, "When this enchantment enters, return target creature card from your graveyard to the battlefield.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, the_returned_creature_dies),
            exile_it_and_return_this,
            "When the creature put onto the battlefield with this enchantment dies, exile it and return this enchantment to its owner's hand.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            exile_the_returned_creature,
            "When this enchantment leaves the battlefield, exile the creature put onto the battlefield with this enchantment.",
        ),
    ],
    ..oracle::DIABOLIC_SERVITUDE
};
