use cantrip_api::*;
use cantrip_mechanics::select::{land_cards, up_to, DIFFERENT_NAMES};
use cantrip_mechanics::{choose, library};
use cantrip_oracle as oracle;

/// "Search your library for up to four land cards with different names and reveal them. An opponent chooses two of those cards. Put the
/// chosen cards into your graveyard and the rest into your hand. Then shuffle." (CR 701.23, 701.20, 608.2d, 701.24a): with one or two
/// cards found all of them go to the graveyard (the ruling), and the library is shuffled even when nothing was found.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Found, land_cards(up_to(4)).with(DIFFERENT_NAMES))?;
    g.reveal(you, &found);
    let chosen = choose::opponent_chooses(g, you, item.object, Purpose::PutIntoGraveyard, found.clone(), 2)?;
    g.put_into_graveyard(&chosen);
    let rest: Vec<ObjectId> = found.into_iter().filter(|card| !chosen.contains(card)).collect();
    library::put_found_into_hand(g, you, &rest, true);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::REALMS_UNCHARTED };
