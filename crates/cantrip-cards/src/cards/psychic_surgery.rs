use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::library::ask_library_order;
use cantrip_mechanics::{choose, select, top_of_library};
use cantrip_oracle as oracle;

const LOOK: Question = Question::new(
    "LookAtTopTwoOfThatLibrary",
    "look at the top two cards of that library?",
    "If you do, you may exile one of them, then put the rest back on top in any order",
    "Look",
    "Don't look",
);

/// "Whenever an opponent shuffles their library": about the player whose library it is.
fn an_opponent_shuffles(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Shuffled { player, .. } if *player != me.controller => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "You may look at the top two cards of that library. You may exile one of those cards. Then put the rest on top of that
/// library in any order" (CR 701.20e, 401.4): two choices, both this ability's controller's, who also orders the rest. A
/// library of one card shows that one (CR 609.3).
fn look_at_the_top_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Target::Player(shuffler) = item.subject else {
        return Ok(());
    };
    let cards = top_of_library(g, shuffler, 2);
    if cards.is_empty() || !ask_may(g, you, item.object, Purpose::Ask(&LOOK))? {
        return Ok(());
    }
    g.look_at(you, &cards);
    let exiled = choose::select(g, you, item.object, Purpose::Exile, cards.clone(), select::cards(select::up_to(1)))?;
    g.exile_all(&exiled);
    let rest: Vec<ObjectId> = cards.into_iter().filter(|card| !exiled.contains(card)).collect();
    let order = ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryTop)?;
    g.arrange_library(shuffler, &order, &[]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SHUFFLED, an_opponent_shuffles),
        look_at_the_top_two,
        "Whenever an opponent shuffles their library, you may look at the top two cards of that library. You may exile one of those cards. Then put the rest on top of that library in any order.",
    )],
    ..oracle::PSYCHIC_SURGERY
};
