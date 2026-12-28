use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield." The history says which it was
/// (`history::put_onto_battlefield_with`).
fn return_target_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    Ok(())
}

/// "When the creature put onto the battlefield with this enchantment dies" (CR 603.10a, 700.4): a creature the linked ability
/// returned, going from the battlefield to a graveyard. One that left any other way is a new object, and this loses track of it (CR 400.7).
fn the_returned_creature_dies(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && history::put_onto_battlefield_with(q, q.linked_to(asker), 0).contains(old) =>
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

/// "Exile the creature put onto the battlefield with this enchantment" (CR 607.2c, 607.3): each of them that is still on the
/// battlefield.
fn exile_the_returned_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = history::put_onto_battlefield_with(g, g.linked(item), 0);
    creatures.retain(|&id| targets::permanent(g, id));
    g.exile_all(&creatures);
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
