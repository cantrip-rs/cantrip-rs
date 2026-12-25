use cantrip_api::*;
use cantrip_mechanics::{choose, cumulative_upkeep, cumulative_upkeep::Payment, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top ten cards of your library, then exile any number of them and put the rest back on top of your library in any order"
/// (CR 701.20e, 608.2c): of a shorter library, all of it.
fn exile_any_number_of_the_top_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let looked = top_of_library(g, player, 10);
    g.look_at(player, &looked);
    let exiled = choose::select(g, player, item.object, Purpose::Exile, looked.clone(), select::cards(select::ANY_NUMBER))?;
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !exiled.contains(card)).collect();
    let order = library::ask_library_order(g, player, item.object, &rest, DestinationKind::LibraryTop)?;
    g.exile_all(&exiled);
    g.arrange_library(player, &order, &[]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::THIS_ENTERS, exile_any_number_of_the_top_ten, "When this enchantment enters, look at the top ten cards of your library, then exile any number of them and put the rest back on top of your library in any order."),
        triggered(
            triggers::THIS_LEAVES,
            |g, item| {
                g.shuffle(item.controller);
                Ok(())
            },
            "When this enchantment leaves the battlefield, shuffle your library.",
        ),
    ],
    ..oracle::ANCESTRAL_KNOWLEDGE
};
