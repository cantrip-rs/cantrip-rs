use cantrip_api::*;
use cantrip_mechanics::exile_for_less::exile_cards_from_hand_for_two_less_each;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "Any number of red cards from your hand": the color word read through this spell's words (CR 612).
fn red_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

/// "As an additional cost to cast this spell, you may exile any number of red cards from your hand. This spell costs {2} less
/// to cast for each card exiled this way" (CR 601.2b, 601.2f, 118.7a): `red_card` is the part's filter.
static EXILE_FOR_LESS: pay::PayRule = exile_cards_from_hand_for_two_less_each(|_, _| "Exile any number of red cards from your hand".into());

/// "Exile the top X cards of your library. You may play up to two of those cards until the end of your next turn." (CR 107.3a,
/// 601.3, 305.1, 611.2a): the cards are exiled together, face up, and which two is chosen by playing them (the ruling), so each may
/// be played, for its costs and at its usual time, until two have been (`PlayGrant::among`).
fn exile_the_top_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, item.x as usize);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let Some(&first) = exiled.first() else { return Ok(()) };
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, among: Some(Among::up_to_two(first)), ..PlayGrant::CAST };
    for card in exiled {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_the_top_x),
    additional_cost: Some(Cost { parts: pay::PayParts::one_filtered(&EXILE_FOR_LESS, 0, red_card), ..Cost::NONE }),
    ..oracle::MARCH_OF_RECKLESS_JOY
};
