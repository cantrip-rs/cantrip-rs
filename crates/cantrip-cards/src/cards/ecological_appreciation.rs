use cantrip_api::*;
use cantrip_mechanics::select::{creature_cards, mana_value_at_most, up_to, DIFFERENT_NAMES};
use cantrip_mechanics::{choose, library};
use cantrip_oracle as oracle;

/// "Search your library and graveyard for up to four creature cards with different names that each have mana value X or less and reveal
/// them. An opponent chooses two of those cards. Shuffle the chosen cards into your library and put the rest onto the battlefield. Exile
/// Ecological Appreciation." (CR 701.23a, 701.20, 608.2d, 701.24a): one search of both zones, the names different across them. A chosen
/// card from the graveyard goes into the library and one from the library is there already; the shuffle is the last step on the library
/// so that the rest are still the cards found, and happens whatever was found.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = creature_cards(up_to(4)).with(DIFFERENT_NAMES).with(mana_value_at_most(item.x as u32));
    let found = library::search_with(g, you, you, item.object, SearchDestination::Found, rule, &[Zone::graveyard(you)])?;
    g.reveal(you, &found);
    let chosen = choose::opponent_chooses(g, you, item.object, Purpose::Choose, found.clone(), 2)?;
    let buried: Vec<ObjectId> = chosen.iter().copied().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard)).collect();
    g.put_into_library(&buried, LibraryPlace::Top);
    let rest: Vec<(ObjectId, PlayerId)> = found.into_iter().filter(|card| !chosen.contains(card)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&rest)?;
    g.shuffle(you);
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ECOLOGICAL_APPRECIATION };
