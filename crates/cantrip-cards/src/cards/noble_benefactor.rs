use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card?",
    "Put that card into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "Each player may search their library for a card and put that card into their hand. Then each player who searched their library this
/// way shuffles" (CR 101.4, 701.23, 701.24): each player in turn order searches or chooses not to before the next does, and then
/// those who searched shuffle in turn order (the ruling of 2008-04-01). The cards found go into the hands together, unrevealed.
fn each_player_may_search_for_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let found = library::each_may_search(g, &order, item.object, &ASK, SearchDestination::Hand, &|_| select::CARD)?;
    let moves: Vec<(ObjectId, Zone)> = found.iter().flat_map(|(player, cards)| cards.iter().map(|&card| (card, Zone::hand(*player)))).collect();
    g.move_together(&moves, MoveReason::Search);
    for (player, _) in found {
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
