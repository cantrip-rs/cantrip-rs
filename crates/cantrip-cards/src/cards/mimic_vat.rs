use cantrip_api::*;
use cantrip_mechanics::{choose, copy, delayed, effects, select, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature dies" (CR 700.4, 603.10a, 111.7): any player's, this artifact too if it was a creature. About
/// the creature, from which "that card" is found.
fn a_nontoken_creature_dies(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if !q.obj(*old).token => triggers::creature_dies(q, asker.source, event).and(Fired::about(Target::Object(*old))),
        _ => None,
    }
}

/// "You may exile that card. If you do, return each other card exiled with this artifact to its owner's graveyard" (CR 400.7e,
/// 607.2a, 608.2c): the card if it is still in the graveyard it went to, both cards of a melded permanent. With nothing exiled
/// this way the cards exiled before stay.
fn may_exile_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    if cards.is_empty() || !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let linked = g.linked(item);
    let exiled = g.exile_with(&cards, linked, false);
    if exiled.iter().any(|&card| g.obj(card).zone.is(ZoneKind::Exile)) {
        let others: Vec<ObjectId> = g.exiled_with(linked).into_iter().filter(|card| !exiled.contains(card)).collect();
        g.put_into_graveyard(&others);
    }
    Ok(())
}

/// "Create a token that's a copy of a card exiled with this artifact. It gains haste. Exile it at the beginning of the next end
/// step" (CR 707.2, 611.2a, 603.7): one card of the controller's choice where a melded permanent left two. With no card exiled no
/// token is made.
fn create_a_hasty_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let among = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, among, select::cards(select::exactly(1)))?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let values = g.copiable_values(card);
    let tokens = copy::create_token_copy_with_haste(g, item, values, Duration::Indefinite)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_nontoken_creature_dies),
            may_exile_that_card,
            "Imprint \u{2014} Whenever a nontoken creature dies, you may exile that card. If you do, return each other card exiled with this artifact to its owner's graveyard.",
        ),
        ability(
            cost("{3}, {T}"),
            create_a_hasty_copy,
            "{3}, {T}: Create a token that's a copy of a card exiled with this artifact. It gains haste. Exile it at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::MIMIC_VAT
};
