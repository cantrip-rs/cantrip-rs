use cantrip_api::*;
use cantrip_mechanics::select::{as_many_as_can, cards, exactly};
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

/// "Search your library for three cards and reveal them. Target opponent chooses one. Put that card into your hand and the rest
/// into your graveyard. Then shuffle." (CR 701.23b, 701.23d, 701.20, 115.1, 701.24a): no quality is stated, so three are found
/// while the library holds three, and all of it when it holds fewer. The opponent is asked of the cards found, the card to the
/// hand and the others to the graveyard move at once, and the library is shuffled even with nothing in it.
fn intuition(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let found = library::search(g, you, you, item.object, SearchDestination::Found, cards(as_many_as_can(3)))?;
    g.reveal(you, &found);
    let chosen = choose::select(g, opponent, item.object, Purpose::PutIntoHand, found.clone(), cards(exactly(1)))?;
    let rest: Vec<ObjectId> = found.into_iter().filter(|card| !chosen.contains(card)).collect();
    library::found_into_graveyard_and_hand(g, you, &rest, &chosen, true);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], intuition), ..oracle::INTUITION };
