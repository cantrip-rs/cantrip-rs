use cantrip_api::select::{part, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{self, up_to};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a nonlegendary green creature card with mana value 3 or less?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "A nonlegendary card" (CR 205.4).
fn nonlegendary(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).supertypes.legendary)
}

/// "You may search your library for a nonlegendary green creature card with mana value 3 or less, put it onto the
/// battlefield, then shuffle." (CR 701.23, 612.2): the "may" is asked first; declining skips the search and the shuffle. Green
/// is a word of this card's text.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !library::ask_may_search(g, item.controller, item.object, &ASK)? {
        return Ok(());
    }
    let rule = select::creature_cards(up_to(1))
        .with(select::of_printed_color(Color::Green))
        .with(select::mana_value_at_most(3))
        .with(part(&(nonlegendary as SelectFn), 0, "nonlegendary"));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a nonlegendary green creature card with mana value 3 or less, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::WOODLAND_BELLOWER
};
