use cantrip_api::*;
use cantrip_mechanics::{library, players, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card?",
    "Put that card into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "Each player may search their library for a card and put that card into their hand. Then each player who searched their library this
/// way shuffles" (CR 101.4, 701.23, 701.24): each player in turn order chooses whether to search and what they find, the cards found go
/// into the hands together, unrevealed, and then the players who searched shuffle in turn order (the ruling).
fn each_player_may_search_for_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut found: Vec<(ObjectId, Zone)> = Vec::new();
    let mut searched: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        if library::ask_may_search(g, player, item.object, &ASK)? {
            let cards = library::search(g, player, player, item.object, SearchDestination::Hand, select::CARD)?;
            found.extend(cards.into_iter().map(|card| (card, Zone::hand(player))));
            searched.push(player);
        }
        Ok(())
    })?;
    g.move_together(&found, MoveReason::Search);
    for player in searched {
        g.shuffle(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        each_player_may_search_for_a_card,
        "When this creature dies, each player may search their library for a card and put that card into their hand. Then each player who searched their library this way shuffles.",
    )],
    ..oracle::NOBLE_BENEFACTOR
};
