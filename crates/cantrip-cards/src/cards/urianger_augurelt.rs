use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library, triggers};
use cantrip_oracle as oracle;

const EXILE: Question = Question::new("ExileTopCardFaceDown", "exile the top card of your library face down?", "", "Exile it", "Leave it");

/// "Look at the top card of your library. You may exile it face down" (CR 406.3, 607.2a): the player told to look at it may go on
/// looking at it for as long as it stays in exile, and no other player may. An empty library shows nothing and asks nothing.
fn look_and_may_exile_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    g.end_sentence();
    if effects::ask_may(g, you, top, Purpose::Ask(&EXILE))? {
        let exiled: Vec<ObjectId> =
            g.exile_face_down(&[top], Some(g.linked(item))).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
        g.look_at(you, &exiled);
    }
    Ok(())
}

/// "Until end of turn, you may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to cast" (CR
/// 601.2f, 607.2a, 611.2a, 305.1): cards this Urianger exiled, one it exiles later this turn among them, for all their costs and at
/// their usual times, a land as a land play. Only a spell cast by this permission costs less, and only generic mana (the rulings).
fn play_cards_exiled_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { lands: true, less: 2, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    g.allow_play_exiled_with(g.linked(item), item.controller, grant, false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE,
            effects::gain_life_amount::<2>,
            "Whenever you play a land from exile or cast a spell from exile, you gain 2 life.",
        ),
        ability(TAP, look_and_may_exile_face_down, "Draw Arcanum \u{2014} {T}: Look at the top card of your library. You may exile it face down."),
        ability(
            TAP,
            play_cards_exiled_with_this,
            "Play Arcanum \u{2014} {T}: Until end of turn, you may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to cast.",
        ),
    ],
    ..oracle::URIANGER_AUGURELT
};
