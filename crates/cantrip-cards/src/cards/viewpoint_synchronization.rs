use cantrip_api::*;
use cantrip_mechanics::{choose, freerunning, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three basic land cards and reveal them. Put two of them onto the battlefield tapped and the
/// other into your hand, then shuffle." (CR 701.23, 701.20, 701.24): fewer than three may be found, or none. Of three found the
/// player says which two enter tapped; with two or fewer found, all of them enter tapped, up to two, and any other goes to hand.
/// Built from the search, the reveal, the choice and the one move the two-one search (Troop of Ponies) uses; only this card
/// wants three.
fn search_three_two_tapped_one_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Found, select::basic_land_cards(select::up_to(3)))?;
    g.reveal(you, &found);
    let onto_battlefield = if found.len() > 2 {
        choose::select(g, you, item.object, Purpose::PutOntoBattlefield, found.clone(), select::cards(select::exactly(2)))?
    } else {
        found.clone()
    };
    let onto: Vec<(ObjectId, PlayerId, bool, PlayerId)> = onto_battlefield.iter().map(|&land| (land, you, true, you)).collect();
    let to_hand: Vec<ObjectId> = found.iter().copied().filter(|c| !onto_battlefield.contains(c)).collect();
    g.put_onto_battlefield_and_into_hand(&onto, &to_hand, MoveReason::Search, true)?;
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_three_two_tapped_one_hand),
    ways: &[freerunning::way(mana("{2}{G}"), "Freerunning {2}{G}")],
    ..oracle::VIEWPOINT_SYNCHRONIZATION
};
