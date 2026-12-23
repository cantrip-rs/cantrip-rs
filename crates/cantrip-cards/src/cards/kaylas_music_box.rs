use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "Look at the top card of your library, then exile it face down. (You may look at it any time.)" (CR 406.3, 607.2a): the player who
/// activated it, and no other, may look at the card for as long as it stays in exile, whoever controls the Music Box (the ruling).
fn look_then_exile_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 1);
    g.look_at(you, &top);
    let by = g.linked(item);
    let exiled: Vec<ObjectId> = g.exile_face_down(&top, Some(by)).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.look_at(you, &exiled);
    Ok(())
}

/// "Until end of turn, you may play cards you own exiled with Kayla's Music Box" (CR 611.2a, 607.2a, 305.1): spells and lands, a card
/// exiled with it later this turn among them, and never one that another player owns.
fn play_your_own_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    g.allow_play_own_exiled_with(g.linked(item), item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), look_then_exile_face_down, "{W}, {T}: Look at the top card of your library, then exile it face down."),
        ability(TAP, play_your_own_this_turn, "{T}: Until end of turn, you may play cards you own exiled with Kayla's Music Box."),
    ],
    ..oracle::KAYLAS_MUSIC_BOX
};
