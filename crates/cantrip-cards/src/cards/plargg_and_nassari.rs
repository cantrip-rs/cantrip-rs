use cantrip_api::*;
use cantrip_mechanics::{choose, library, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, each player exiles cards from the top of their library until they exile a nonland card"
/// (CR 701.13a, 101.4): in turn order from the active player, each player's cards are exiled up to and including their nonland
/// card; the lands exiled on the way stay in exile. "An opponent chooses a nonland card exiled this way" (CR 608.2d) is asked of
/// the nonland cards only. "You may cast up to two spells from among the other cards exiled this way without paying their mana
/// costs" (CR 608.2g, 118.9): the chosen card is left out, and the lands cannot be cast.
fn exile_choose_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut exiled: Vec<ObjectId> = Vec::new();
    let mut nonland: Vec<ObjectId> = Vec::new();
    for player in g.state().apnap().collect::<Vec<_>>() {
        let (cards, hit) = library::exile_until_nonland(g, player, None, &|_, _| true);
        exiled.extend(cards);
        nonland.extend(hit);
    }
    let chosen = choose::opponent_chooses_one(g, item.controller, item.object, Purpose::Choose, nonland)?;
    let others: Vec<ObjectId> = exiled.into_iter().filter(|card| Some(*card) != chosen).collect();
    choose::cast_up_to_free(g, item.controller, item.object, &others, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, exile_choose_and_cast, "At the beginning of your upkeep, each player exiles cards from the top of their library until they exile a nonland card. An opponent chooses a nonland card exiled this way. You may cast up to two spells from among the other cards exiled this way without paying their mana costs.")],
    ..oracle::PLARGG_AND_NASSARI
};
