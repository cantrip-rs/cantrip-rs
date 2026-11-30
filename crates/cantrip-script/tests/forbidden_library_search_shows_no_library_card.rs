//! A search of "graveyard, hand, and library" whose library search a spell can't cause (Ashiok, Dream Render, CR 101.2)
//! searches the graveyard and hand alone: no card of the library is named anywhere in the question, so none is shown to the
//! searcher (`Event::Shown`) - not even the library's cards of the name, which the search's rule once listed as eligible.

use cantrip_engine::*;
use cantrip_script::{GameScript, run};

#[test]
fn the_end_under_an_opponents_ashiok_shows_its_searcher_no_card_of_the_library() {
    let script = GameScript::parse(
        include_str!("../../../scenarios/the-end-under-an-opponents-ashiok-searches-the-hand-but-not-the-library.cantrip"),
        "the-end-under-ashiok",
    )
    .unwrap();
    let result = run(&script).unwrap_or_else(|e| panic!("{}", e.report));
    let game = &result.game;
    let library: Vec<ObjectId> = game.state.zone(Zone::library(PlayerId(0))).to_vec();
    // The Ornithopter left in the library is one of them: a card of the name, never looked at.
    assert!(library.iter().any(|&c| game.known_name(c) == "Ornithopter"));
    let shown: Vec<&str> = game
        .log
        .iter()
        .filter_map(|r| match r.event {
            Event::Shown { player: PlayerId(0), card } if library.contains(&card) => Some(game.known_name(card)),
            _ => None,
        })
        .collect();
    assert!(shown.is_empty(), "library cards shown to the searcher: {shown:?}");
}
