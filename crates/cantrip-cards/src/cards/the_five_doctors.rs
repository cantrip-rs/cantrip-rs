use cantrip_api::*;
use cantrip_mechanics::{kicker as kicked, library, select};
use cantrip_oracle as oracle;

const SEARCH_LIBRARY: Question = Question::new("Search", "search your library as well as your graveyard?", "", "Search library", "Graveyard only");

/// "Search your library and/or graveyard for up to five Doctor cards, reveal them, and put them into your hand. If you search your library
/// this way, shuffle. If this spell was kicked, put those cards onto the battlefield instead of putting them into your hand." (CR 701.23,
/// 701.20a, 614.1a): cards with the creature type, a word (CR 612.2), in either zone or both.
fn find_the_doctors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let doctor = g.words(item.object).subtype(Subtype::Doctor);
    let doctors = select::cards(select::up_to(5)).with(select::subtype_card(doctor)).called("Doctor");
    let graveyard = [Zone::graveyard(you)];
    if !kicked::with_first(item) {
        return library::search_zone_and_or_library_to_hand(g, you, item.object, &graveyard, &SEARCH_LIBRARY, doctors);
    }
    let (found, searched_library) = library::search_zone_and_or_library(
        g,
        you,
        item.object,
        &graveyard,
        SearchDestination::Battlefield,
        Purpose::PutOntoBattlefield,
        &SEARCH_LIBRARY,
        doctors,
    )?;
    g.reveal(you, &found);
    g.put_all_onto_battlefield(&found.iter().map(|&card| (card, you)).collect::<Vec<_>>())?;
    if searched_library {
        g.end_sentence();
        g.shuffle(you);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{5}")),
    spell: spell(&[], find_the_doctors),
    ..oracle::THE_FIVE_DOCTORS
};
