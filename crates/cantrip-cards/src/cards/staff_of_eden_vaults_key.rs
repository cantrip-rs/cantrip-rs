use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target legendary permanent card not named Staff of Eden, Vault's Key from a graveyard" (CR 115.1, 110.4a, 201.2): in any
/// player's graveyard.
fn legendary_permanent_card_not_named_this(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(card) = t else { return false };
    let chars = q.chars(card);
    q.state().obj(card).zone.is(ZoneKind::Graveyard)
        && chars.supertypes.legendary
        && targets::is_permanent_card(&chars)
        && !library::object_has_name(q, card, q.card_id(&CARD))
}

/// "Put it onto the battlefield under your control" (CR 110.2a).
fn put_it_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    Ok(())
}

/// "Draw a card for each permanent you control but don't own" (CR 108.3, 108.4).
fn draw_for_each_permanent_you_control_but_dont_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let borrowed = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).owner != you).count();
    g.draw(you, borrowed as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            put_it_onto_the_battlefield,
            "When Staff of Eden enters, put target legendary permanent card not named Staff of Eden, Vault's Key from a graveyard onto the battlefield under your control.",
        )
        .targets(&[target(legendary_permanent_card_not_named_this)]),
        ability(TAP, draw_for_each_permanent_you_control_but_dont_own, "{T}: Draw a card for each permanent you control but don't own."),
    ],
    ..oracle::STAFF_OF_EDEN_VAULTS_KEY
};
