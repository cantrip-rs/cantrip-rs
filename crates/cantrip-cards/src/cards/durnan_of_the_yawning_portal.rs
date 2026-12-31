use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Look at the top four cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library
/// in any order. For as long as that card remains exiled, you may cast it. That spell has undaunted." (CR 401.4, 601.3, 702.125a): it is
/// exiled face up, and cast at the times and for the cost the card has, less {1} for each opponent (`PlayGrant::undaunted`).
fn exile_a_creature_card_of_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 4);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::CREATURE_CARD)?;
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !chosen.contains(card)).collect();
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    let exiled: Vec<ObjectId> = g.exile_all(&chosen).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    g.arrange_library(you, &[], &order);
    for card in exiled {
        g.allow_play(card, you, PlayGrant { undaunted: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_a_creature_card_of_four,
        "Whenever Durnan attacks, look at the top four cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library in any order. For as long as that card remains exiled, you may cast it. That spell has undaunted. (It costs {1} less to cast for each opponent.)",
    )],
    ..oracle::DURNAN_OF_THE_YAWNING_PORTAL
};
