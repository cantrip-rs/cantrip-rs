use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards and reveal them, then roll a d20. 9 or less | Put those cards into your hand,
/// then shuffle. 10—19 | Put one of those cards onto the battlefield tapped and the other into your hand, then shuffle. 20+ | Put
/// those cards onto the battlefield tapped, then shuffle." (CR 701.23, 706.3): the cards are found and revealed before the roll, stay
/// in the library while it is made, and a lone card goes onto the battlefield on 10—19.
fn search_then_roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Found, select::basic_land_cards(select::up_to(2)))?;
    g.reveal(you, &found);
    let onto_battlefield = match g.roll_die(you, 20).result {
        ..=9 => Vec::new(),
        10..=19 if found.len() > 1 => {
            choose::select(g, you, item.object, Purpose::PutOntoBattlefield, found.clone(), select::cards(select::exactly(1)))?
        }
        10.. => found.clone(),
    };
    let to_hand: Vec<ObjectId> = found.into_iter().filter(|card| !onto_battlefield.contains(card)).collect();
    let onto: Vec<(ObjectId, PlayerId, bool, PlayerId)> = onto_battlefield.into_iter().map(|land| (land, you, true, you)).collect();
    g.put_onto_battlefield_and_into_hand(&onto, &to_hand, MoveReason::Search, true)?;
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search_then_roll,
        "When this creature enters, search your library for up to two basic land cards and reveal them, then roll a d20.\n9 or less | Put those cards into your hand, then shuffle.\n10\u{2014}19 | Put one of those cards onto the battlefield tapped and the other into your hand, then shuffle.\n20+ | Put those cards onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::DRUID_OF_THE_EMERALD_GROVE
};
