use cantrip_api::*;
use cantrip_mechanics::{choose, library, pump, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, exile the top eight cards of your library. You may cast an Aura spell from among them without
/// paying its mana cost. Then put the rest on the bottom of your library in a random order." (CR 701.13a, 608.2g, 118.9, 401.4)
///
/// The top eight cards of the controller's library are exiled together, and the controller may cast an Aura card among them for
/// nothing, as the trigger resolves, choosing one or declining (CR 608.2d); the Aura's spell is judged as it would be (CR 601.3e,
/// `Game::chars_as_cast`). Then - after that cast, so the Aura cast is not in exile any more - what is left of them goes to the
/// bottom of the library in a random order (CR 401.4). An Aura with {X} in its cost is cast with X of 0 (2026 ruling).
fn exile_eight_and_may_cast_an_aura_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 8);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    let aura = g.words(item.object).subtype(Subtype::Aura);
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &exiled,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, w| g.chars_as_cast(card, w.way, you).has_subtype(aura),
    )?;
    g.end_sentence();
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

/// "Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Auras you control." X is counted
/// as this resolves (CR 608.2h), over the controller's permanents: an Aura an opponent controls adds nothing.
fn attack_pump_per_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let auras = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).has_subtype(aura)).count() as i32;
    pump(g, item.object, item.object, auras, auras);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_eight_and_may_cast_an_aura_free, "When this creature enters, exile the top eight cards of your library. You may cast an Aura spell from among them without paying its mana cost. Then put the rest on the bottom of your library in a random order."),
        triggered(triggers::THIS_ATTACKS, attack_pump_per_aura, "Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Auras you control."),
    ],
    ..oracle::HERALD_OF_AMITY
};
