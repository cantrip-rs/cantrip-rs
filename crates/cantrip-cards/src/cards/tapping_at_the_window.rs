use cantrip_api::*;
use cantrip_mechanics::{choose, flashback, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the
/// rest into your graveyard." (CR 701.20a, 404.3): the others are never revealed, only put where everyone sees them.
fn tapping_at_the_window(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 3);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let one = select::creature_cards(select::up_to(1));
    let chosen = choose::select(g, you, item.object, Purpose::Reveal, looked.clone(), one)?;
    if !chosen.is_empty() {
        g.reveal(you, &chosen);
        g.return_to_hand_revealed(&chosen);
    }
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !chosen.contains(card)).collect();
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tapping_at_the_window),
    ways: &[flashback::way(cost("{2}{G}"), "Flashback {2}{G}")],
    ..oracle::TAPPING_AT_THE_WINDOW
};
