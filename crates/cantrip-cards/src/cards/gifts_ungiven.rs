use cantrip_api::*;
use cantrip_mechanics::select::{cards, exactly, up_to, DIFFERENT_NAMES};
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

/// "Search your library for up to four cards with different names and reveal them. Target opponent chooses two of those cards.
/// Put the chosen cards into your graveyard and the rest into your hand. Then shuffle." (CR 701.23, 701.20, 115.1, 701.24a):
/// with one or two cards found the opponent has to choose all of them (the ruling), and the library is shuffled even when
/// nothing was found. The cards go to the graveyard and the hand at once.
fn gifts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let found = library::search(g, you, you, item.object, SearchDestination::Found, cards(up_to(4)).with(DIFFERENT_NAMES))?;
    g.reveal(you, &found);
    let chosen = choose::select(g, opponent, item.object, Purpose::PutIntoGraveyard, found.clone(), cards(exactly(2)))?;
    let rest: Vec<ObjectId> = found.into_iter().filter(|card| !chosen.contains(card)).collect();
    library::found_into_graveyard_and_hand(g, you, &chosen, &rest, true);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], gifts), ..oracle::GIFTS_UNGIVEN };
