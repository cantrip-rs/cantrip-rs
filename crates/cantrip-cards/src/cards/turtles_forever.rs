use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::library::searched_portion;
use cantrip_mechanics::select::{creature_cards, up_to, DIFFERENT_NAMES, LEGENDARY};
use cantrip_oracle as oracle;

/// "Search your library and/or outside the game for exactly four legendary creature cards you own with different names
/// (CR 701.23, 701.23j), then reveal those cards. An opponent chooses two of them. Put the chosen cards into your hand and
/// shuffle the rest into your library."
///
/// The library and the cards owned outside the game are searched together, one selection over both. The two the opponent
/// chooses come into the hand, and the rest go into the library, which is shuffled (also when nothing was found, as the
/// search was made). A library card moves to the hand; one from outside the game comes in from there (CR 400.11b). The cards outside
/// the game are listed as the search is made: a player another controls while they search may not choose one (`outside_the_game`).
fn search_reveal_and_split(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = g.searching(&[LibrarySearch::own(you)], &mut |g| {
        // Under an opponent's Ashiok only outside the game is searched (CR 101.2).
        let may_search = g.may_search(you, you);
        let library = if may_search { searched_portion(g, you, you) } else { Vec::new() };
        let rule = creature_cards(up_to(4)).with(LEGENDARY).with(DIFFERENT_NAMES).called("legendary creature");
        let shown: Vec<ObjectId> = g.outside_the_game(you).into_iter().chain(library).collect();
        // The player is told what they search: the cards they own outside the game, and the library unless it can't be searched.
        let zones = if may_search { ZoneKinds::of(&[ZoneKind::Sideboard, ZoneKind::Library]) } else { ZoneKinds::of(&[ZoneKind::Sideboard]) };
        let request = RequestKind::SearchLibrary { source: item.object, library: shown, rule: Box::new(rule), destination: SearchDestination::Hand, zones };
        Ok(vec![if let Answer::Cards(cards) = g.ask(you, request)? { cards } else { Vec::new() }])
    })?;
    let found = found.concat();
    g.reveal(you, &found);
    let taken = choose::opponent_chooses(g, you, item.object, Purpose::PutIntoHand, found.clone(), 2)?;
    let (from_outside, from_library): (Vec<ObjectId>, Vec<ObjectId>) = taken.iter().partition(|&&card| g.obj(card).zone.is(ZoneKind::Sideboard));
    g.bring_into_hand_revealed(&from_outside);
    let moves: Vec<(ObjectId, Zone)> = from_library.iter().map(|&card| (card, Zone::hand(you))).collect();
    g.move_together_revealed(&moves, MoveReason::Search);
    g.end_sentence();
    let rest: Vec<ObjectId> = found.into_iter().filter(|card| !taken.contains(card)).collect();
    // The rest were revealed, so they go back as cards all players saw (CR 701.20a), and the library is then shuffled.
    let moves: Vec<(ObjectId, Zone)> = rest.iter().map(|&card| (card, Zone::library(you))).collect();
    g.move_together_revealed(&moves, MoveReason::Search);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_reveal_and_split),
    ..oracle::TURTLES_FOREVER
};
