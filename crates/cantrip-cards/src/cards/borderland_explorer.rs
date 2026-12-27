use cantrip_api::*;
use cantrip_mechanics::{choose, lands, library, players, select, triggers};
use cantrip_oracle as oracle;

/// "Each player may discard a card. Each player who discarded a card this way may search their library for a basic land card, reveal
/// it, put it into their hand, then shuffle." The players choose in turn order and the chosen cards are discarded together (CR 101.4);
/// then each player whose card really was discarded chooses in turn order whether to search and what to find, the lands found go to
/// the hands together, and those who searched shuffle. The lands are set aside as they are found and revealed at once when every player
/// has searched (the ruling), so that a later player doesn't know what an earlier one found.
fn each_may_discard_then_each_who_did_may_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        chosen.extend(choose::select(g, player, item.object, Purpose::Discard, hand, select::cards(select::up_to(1)))?);
        Ok(())
    })?;
    let discarded = g.discard_together(&chosen);
    let discarders: Vec<PlayerId> = players.into_iter().filter(|&p| discarded.iter().any(|&card| g.state().obj(card).owner == p)).collect();
    let mut found: Vec<(ObjectId, Zone)> = Vec::new();
    let mut searched: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &discarders, |g, player| {
        if library::ask_may_search(g, player, item.object, &lands::FETCH_BASIC_TO_HAND)? {
            let land = library::search(g, player, player, item.object, SearchDestination::Hand, select::BASIC_LAND_CARD)?;
            found.extend(land.into_iter().map(|card| (card, Zone::hand(player))));
            searched.push(player);
        }
        Ok(())
    })?;
    for &(card, _) in &found {
        g.reveal(g.state().obj(card).owner, &[card]);
    }
    g.move_together_revealed(&found, MoveReason::Search);
    for player in searched {
        g.shuffle(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_may_discard_then_each_who_did_may_search,
        "When this creature enters, each player may discard a card. Each player who discarded a card this way may search their library for a basic land card, reveal it, put it into their hand, then shuffle.",
    )],
    ..oracle::BORDERLAND_EXPLORER
};
