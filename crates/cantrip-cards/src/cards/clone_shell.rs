use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library, exile one face down, then put the rest on the bottom of your library in any order"
/// (CR 406.3, 607.2a, 401.4): one must go, a creature card or not (the 2020-08-07 ruling), and a shorter library shows what it has
/// (CR 609.3). The player who looked at the card and exiled it may go on looking at it (CR 406.3), and nobody else may.
fn look_at_four_exile_one_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 4);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::CARD)?;
    let exiled = g.exile_face_down(&chosen, Some(g.linked(item)));
    g.look_at(you, &exiled);
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !chosen.contains(card)).collect();
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &order);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            look_at_four_exile_one_face_down,
            "Imprint \u{2014} When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom of your library in any order.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::turn_exiled_card_up_creature_onto_battlefield,
            "When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.",
        ),
    ],
    ..oracle::CLONE_SHELL
};
