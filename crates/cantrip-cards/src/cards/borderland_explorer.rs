use cantrip_api::*;
use cantrip_mechanics::{choose, lands, library, players, select, triggers};
use cantrip_oracle as oracle;

/// "Each player may discard a card. Each player who discarded a card this way may search their library for a basic land card, reveal
/// it, put it into their hand, then shuffle." The players choose in turn order and the chosen cards are discarded together (CR 101.4);
/// then each player whose card really was discarded chooses in turn order whether to search, those who will search at once (CR 608.2e,
/// 701.23i), the lands found go to the hands together, and those who searched shuffle. The lands are set aside as they are found and
/// revealed at once when every player has searched (the ruling), so that a later player doesn't know what an earlier one found.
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
    let searching = library::each_may_search(g, &discarders, item.object, &lands::FETCH_BASIC_TO_HAND)?;
    let found = library::search_together(g, &searching, item.object, SearchDestination::Hand, &|_| select::BASIC_LAND_CARD)?;
    let moves: Vec<(ObjectId, Zone)> = found.iter().flat_map(|(player, lands)| lands.iter().map(|&land| (land, Zone::hand(*player)))).collect();
    for (player, lands) in &found {
        g.reveal(*player, lands);
    }
    g.move_together_revealed(&moves, MoveReason::Search);
    for (player, _) in found {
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
