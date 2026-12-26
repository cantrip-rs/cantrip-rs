use cantrip_api::*;
use cantrip_mechanics::{flashback, library::{self, ask_may_search}, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card with flashback or disturb?",
    "It goes into your graveyard, then you shuffle",
    "Search",
    "Don't search",
);

/// "A card with flashback or disturb" (CR 702.34a, 702.146a): the card has one of those keywords itself, in the library.
fn with_flashback_or_disturb(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| flashback::has_flashback(q, card) || q.card(q.chars(card).card).ways.iter().any(|way| way.kind == WayKind::Disturb))
}

const WITH_FLASHBACK_OR_DISTURB: select::Part = select::part(&(with_flashback_or_disturb as SelectFn), 0, "");

/// "You may search your library for a card with flashback or disturb, put it into your graveyard, then shuffle" (CR 701.23b, 701.24a).
fn search_for_flashback_or_disturb(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if ask_may_search(g, you, item.object, &ASK)? {
        let rule = select::Selection::of(select::up_to(1), &[WITH_FLASHBACK_OR_DISTURB]).called("card with flashback or disturb");
        library::find_to_graveyard(g, you, item.object, rule)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, search_for_flashback_or_disturb, "When this creature enters, you may search your library for a card with flashback or disturb, put it into your graveyard, then shuffle.")],
    ..oracle::PHANTOM_CARRIAGE
};
