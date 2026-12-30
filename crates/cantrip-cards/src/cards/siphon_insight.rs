use cantrip_api::*;
use cantrip_mechanics::{choose, flashback, library, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top two cards of target opponent's library. Exile one of them face down and put the other on the bottom of that library.
/// You may play the exiled card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that
/// spell." (CR 406.3, 601.3, 609.4b): only you know which was exiled and may look at it (the rulings); a land is played as usual (CR 305.1).
/// With one card in the library it is exiled.
fn siphon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let seen = top_of_library(g, opponent, 2);
    g.look_at(you, &seen);
    g.end_sentence();
    let one = choose::select(g, you, item.object, Purpose::Exile, seen.clone(), select::cards(select::exactly(1)))?;
    let rest: Vec<ObjectId> = seen.into_iter().filter(|card| !one.contains(card)).collect();
    library::exile_face_down_may_look_and_play(g, &one, you, PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST });
    g.put_into_library(&rest, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], siphon),
    ways: &[flashback::way(cost("{1}{U}{B}"), "Flashback {1}{U}{B}")],
    ..oracle::SIPHON_INSIGHT
};
