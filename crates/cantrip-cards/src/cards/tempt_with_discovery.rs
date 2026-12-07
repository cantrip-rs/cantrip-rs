use cantrip_api::*;
use cantrip_mechanics::{library, players, select};
use cantrip_oracle as oracle;

/// What "each opponent may search their library for a land card and put it onto the battlefield" asks.
const OFFER: Question = Question::new(
    "SearchLibrary",
    "search your library for a land card?",
    "It goes onto the battlefield, then you shuffle",
    "Search",
    "Don't search",
);

/// "Search your library for a land card and put it onto the battlefield" (CR 701.23): `player` finds one or none (CR 701.23b).
/// The shuffle is not part of it: it comes at the end of the spell. A search the spell can't cause (`Game::may_search`,
/// CR 101.2) is not made, so false is given and the player shuffles nothing. The land enters on its own, the searches that
/// follow it being separate instructions. The controller's first and third sentences search the library before any shuffle,
/// which is one search for all the cards (CR 701.23h): the engine records it once.
fn search_land(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<bool, Suspend> {
    if !g.may_search(player, player) {
        return Ok(false);
    }
    let found = library::search(g, player, player, source, SearchDestination::Battlefield, select::LAND_CARD)?;
    g.put_all_onto_battlefield_as(&found.into_iter().map(|land| (land, player, false)).collect::<Vec<_>>())?;
    Ok(true)
}

/// "Tempting offer - Search your library for a land card and put it onto the battlefield. Each opponent may search their
/// library for a land card and put it onto the battlefield. For each opponent who searches a library this way, search your
/// library for a land card and put it onto the battlefield. Then each player who searched a library this way shuffles."
/// The opponents decide in turn order starting on the controller's left, each knowing the decisions before (ruling
/// 2013-10-17); the offer taken, their searches happen together, their lands entering at once (CR 101.4, 701.23i). Then the
/// controller's search happens once for each opponent who searched, one land at a time (CR 701.23); the sentences are done in
/// order (CR 608.2c), but the controller searches their library only once, the later finds being part of that search
/// (CR 701.23h). The opponents' searches are simultaneous: they choose in APNAP order (CR 701.23i, 101.4); an opponent who
/// has left the game by their turn to choose does not search and is not counted (CR 800.4a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let source = item.object;
    let mut searched: Vec<PlayerId> = Vec::new();
    if search_land(g, me, source)? {
        searched.push(me);
    }
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().turn_order_from(me).filter(|&p| g.state().opponents(me).any(|o| o == p)).collect();
    let mut accepted: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        if library::ask_may_search(g, opponent, source, &OFFER)? {
            accepted.push(opponent);
        }
        Ok(())
    })?;
    let mut lands: Vec<(ObjectId, PlayerId, bool)> = Vec::new();
    let searching: Vec<PlayerId> = g.state().apnap().filter(|p| accepted.contains(p)).collect();
    let mut opponents_searched: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &searching, |g, opponent| {
        let found = library::search(g, opponent, opponent, source, SearchDestination::Battlefield, select::LAND_CARD)?;
        lands.extend(found.into_iter().map(|land| (land, opponent, false)));
        opponents_searched.push(opponent);
        Ok(())
    })?;
    g.put_all_onto_battlefield_as(&lands)?;
    searched.extend(opponents_searched.iter().copied());
    g.end_sentence();
    for _ in &opponents_searched {
        search_land(g, me, source)?;
    }
    g.end_sentence();
    let order: Vec<PlayerId> = g.state().apnap().filter(|p| searched.contains(p)).collect();
    for player in order {
        g.shuffle(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TEMPT_WITH_DISCOVERY };
