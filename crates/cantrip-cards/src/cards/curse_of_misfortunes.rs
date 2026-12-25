use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{attach, library, same_name, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Curse card with a new name?",
    "Put it onto the battlefield attached to enchanted player, then shuffle",
    "Search",
    "Don't search",
);

/// "That doesn't have the same name as a Curse attached to enchanted player" (CR 201.2a), `player` that player's number.
fn named_unlike_each_curse_attached(q: &dyn Query, choice: &Choice, player: u32) -> Verdict {
    let curses = attach::curses_attached_to(q, PlayerId(player as u8));
    Verdict::each(choice, |card| !curses.iter().any(|&curse| same_name(q, card, curse)))
}

/// "You may search your library for a Curse card that doesn't have the same name as a Curse attached to enchanted player, put it onto
/// the battlefield attached to that player, then shuffle" (CR 701.23, 303.4f): under your control. A Curse that can't enchant that
/// player stays in the library (CR 303.4i). An Aura that has left is read as it last was (CR 608.2h).
fn may_search_for_a_curse_with_a_new_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.obj(item.object).attached_player else { return Ok(()) };
    let you = item.controller;
    if library::ask_may_search(g, you, item.object, &ASK)? {
        let rule = Selection::new(select::up_to(1)).called("Curse").with(select::subtype_card(Subtype::Curse)).with(select::part(
            &(named_unlike_each_curse_attached as SelectFn),
            u32::from(player.0),
            "without the name of a Curse attached to that player",
        ));
        for curse in library::search(g, you, you, item.object, SearchDestination::Battlefield, rule)? {
            g.put_onto_battlefield_attached_to_player(curse, you, player)?;
        }
        g.shuffle(you);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_search_for_a_curse_with_a_new_name,
        "At the beginning of your upkeep, you may search your library for a Curse card that doesn't have the same name as a Curse attached to enchanted player, put it onto the battlefield attached to that player, then shuffle.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_MISFORTUNES
};
