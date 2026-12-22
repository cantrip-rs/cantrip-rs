use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When this creature is put into your graveyard from the battlefield" (CR 603.10a, 109.5): its owner's graveyard is the one it
/// goes to (CR 400.3), so the ability triggers only if its last controller owned it.
fn this_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.obj(me.source).owner == me.controller { triggers::this_dies(q, me.source, event) } else { None }
}

/// "Exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile and put it back on top of
/// your library" (CR 406.3, 401.4). With fewer than six cards in the library, or with this card no longer in the graveyard,
/// nothing is exiled and the ability does nothing (the 2024-01-12 ruling). The pile is shuffled by itself, one card after
/// another drawn from it at random, and lies on a library that is not shuffled.
fn exile_it_and_top_six_then_shuffle_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    // "It" is the card this creature became in the graveyard (CR 400.7e), every card of a merged one (CR 731.3c).
    let mut pile: Vec<ObjectId> = g.found_all_after_move(item.object).into_iter().filter(|&c| g.obj(c).zone == Zone::graveyard(you)).collect();
    let top = top_of_library(g, you, 6);
    if pile.is_empty() || top.len() < 6 {
        return Ok(());
    }
    pile.extend(top);
    let mut exiled = g.exile_face_down(&pile, Some(g.linked(item)));
    let mut shuffled = Vec::new();
    while !exiled.is_empty() {
        let next = g.choose_at_random(exiled.len());
        shuffled.push(exiled.remove(next));
    }
    g.put_into_library(&shuffled, LibraryPlace::Top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_is_put_into_your_graveyard),
        exile_it_and_top_six_then_shuffle_back,
        "Praesidium Protectiva \u{2014} When this creature is put into your graveyard from the battlefield, exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile and put it back on top of your library.",
    )],
    miracle: Some(mana("{1}{W}")),
    ..oracle::TRIUMPH_OF_SAINT_KATHERINE
};
