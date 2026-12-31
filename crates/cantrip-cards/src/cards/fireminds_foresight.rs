use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "An instant card" (CR 205.2a), as the card is in the library.
fn instant(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const INSTANT: select::Part = select::part(&(instant as SelectFn), 0, "");

/// "An instant card with mana value 3 ... 2 and 1" (CR 202.3): an {X} is 0 in a library (CR 202.3e), a split card's halves are
/// added (CR 709.4b).
const THREE: Selection = Selection::of(select::up_to(1), &[INSTANT, select::mana_value_exactly(3)]).called("instant with mana value 3");
const TWO: Selection = Selection::of(select::up_to(1), &[INSTANT, select::mana_value_exactly(2)]).called("instant with mana value 2");
const ONE: Selection = Selection::of(select::up_to(1), &[INSTANT, select::mana_value_exactly(1)]).called("instant with mana value 1");

/// "Search your library for an instant card with mana value 3, reveal it, and put it into your hand. Then repeat this process for
/// instant cards with mana values 2 and 1. Then shuffle." (CR 701.23, 701.20a, 608.2c): three searches in turn, each card revealed
/// and put into the hand before the next, and one shuffle at the end; a search may find nothing (CR 701.23b).
fn search_three_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    for rule in [THREE, TWO, ONE] {
        let found = library::search(g, you, you, item.object, SearchDestination::Hand, rule)?;
        g.reveal(you, &found);
        library::put_found_into_hand(g, you, &found, true);
        g.end_sentence();
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_three_times), ..oracle::FIREMINDS_FORESIGHT };
