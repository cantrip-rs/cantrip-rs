use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature enters, if it entered from your graveyard or you cast it from your graveyard" (CR 603.2, 603.4).
fn when_creature_enters(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, .. } = *event else { return None };
    if q.chars(new).is(CardType::Creature) { triggers::a_permanent_enters_from_your_graveyard(q, asker, event) } else { None }
}

/// "Return this card from your graveyard to the battlefield tapped at the beginning of the next end step" (CR 603.7): the
/// delayed ability puts the card, tapped, onto the battlefield.
fn delayed_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_all_onto_battlefield_as(&[(item.object, item.controller, true)])?;
    Ok(())
}

/// "If it entered from your graveyard or you cast it from your graveyard" (CR 603.4): checked again as the ability resolves,
/// from the history, since the creature has entered by then; if so, the card returns at the beginning of the next end step.
fn if_entered_graveyard_cast_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if triggers::entered_or_was_cast_from_graveyard_of(g, item.controller, creature) {
        delayed::at_next_end_step(g, item, 0, Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
                when_asked(EventMask::ZONE_CHANGE, when_creature_enters),
                if_entered_graveyard_cast_graveyard,
                "Whenever a creature enters, if it entered from your graveyard or you cast it from your graveyard, return this card from your graveyard to the battlefield tapped at the beginning of the next end step.",
            )
            .functions_in(ZoneKinds::of(&[ZoneKind::Graveyard])),
    ],
    delayed: &[
        delayed_trigger(
            delayed_1,
            "Return this card from your graveyard to the battlefield tapped.",
        ),
    ],
    ..oracle::PRIZED_AMALGAM
};
