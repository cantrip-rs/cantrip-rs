use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a noncreature artifact card?",
    "It goes onto the battlefield, then you shuffle",
    "Search",
    "Don't search",
);

fn noncreature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).is(CardType::Creature))
}

/// "A noncreature artifact card" (CR 205.2a), which may be left unfound (CR 701.23b).
const NONCREATURE_ARTIFACT_CARD: Selection =
    Selection::of(select::up_to(1), &[select::ARTIFACT, select::part(&(noncreature as SelectFn), 0, "")]).called("noncreature artifact");

/// "Target artifact creature's controller sacrifices it. That player may search their library for a noncreature artifact card, put it
/// onto the battlefield, then shuffle." (CR 701.21a, 701.23): "that player" is whoever controls the creature as the ability resolves,
/// not its owner. They may search even if the creature could not be sacrificed (the 2020-08-07 ruling); with the target illegal the
/// ability does not resolve and no one searches (CR 608.2b).
fn its_controller_sacrifices_it_and_may_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let they = g.controller(creature);
    g.sacrifice(they, &[creature]);
    if library::ask_may_search(g, they, item.object, &ASK)? {
        library::find_to_battlefield(g, they, item.object, NONCREATURE_ARTIFACT_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        its_controller_sacrifices_it_and_may_search,
        "{T}: Target artifact creature's controller sacrifices it. That player may search their library for a noncreature artifact card, put it onto the battlefield, then shuffle.",
    )
    .targets(&[targets::ARTIFACT_CREATURE])],
    ..oracle::ARCUM_DAGSSON
};
