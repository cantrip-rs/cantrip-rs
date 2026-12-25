use cantrip_api::*;
use cantrip_mechanics::select::{creature_cards, up_to, DIFFERENT_POWERS};
use cantrip_mechanics::{choose, library};
use cantrip_oracle as oracle;

/// "Search your library for up to four creature cards with different powers and reveal them. An opponent chooses two of those cards.
/// Shuffle the chosen cards into your library and put the rest into your hand." (CR 701.23, 701.20, 208.1, 608.2d, 701.24a): the chosen
/// cards never leave the library, which is shuffled as the last step so that the rest are still the cards found; with one or two cards
/// found all of them stay, and the shuffle happens whatever was found.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Found, creature_cards(up_to(4)).with(DIFFERENT_POWERS))?;
    g.reveal(you, &found);
    let chosen = choose::opponent_chooses(g, you, item.object, Purpose::Choose, found.clone(), 2)?;
    let rest: Vec<ObjectId> = found.into_iter().filter(|card| !chosen.contains(card)).collect();
    library::put_found_into_hand(g, you, &rest, true);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::THREATS_UNDETECTED };
