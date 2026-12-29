use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, you may get two rad counters" (CR 122.1i).
fn may_get_two_rad_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        g.give_rad(item.controller, 2);
    }
    Ok(())
}

/// "Target land card in a graveyard that was milled this turn" (CR 115.1, 701.17a, 400.7): in any player's graveyard, still the
/// object a mill this turn put there. A card put there from a library without the word "mill" is none (ruling).
fn land_card_milled_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(card) = t else { return false };
    q.state().obj(card).zone.is(ZoneKind::Graveyard)
        && q.chars(card).is(CardType::Land)
        && history::put_into_graveyard_this_turn(q, card).is_some_and(|(_, reason)| reason == ZoneReason::Mill)
}

/// "Put it onto the battlefield tapped under your control."
fn put_it_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::LANDFALL, may_get_two_rad_counters, "Landfall \u{2014} Whenever a land you control enters, you may get two rad counters."),
        ability(
            TAP,
            put_it_onto_the_battlefield_tapped,
            "{T}: Put target land card in a graveyard that was milled this turn onto the battlefield tapped under your control.",
        )
        .targets(&[target(land_card_milled_this_turn)]),
    ],
    ..oracle::TATO_FARMER
};
