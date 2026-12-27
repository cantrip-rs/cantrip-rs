use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "An instant card" (CR 205.2a), as the card is in the library.
fn instant(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const BLUE_INSTANT_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::of_printed_color(Color::Blue), select::part(&(instant as SelectFn), 0, "")],
)
.called("blue instant");

/// "Search your library for a blue instant card, reveal that card, put it into your hand, then shuffle." "Blue" is read through
/// this spell's words (CR 612.2); the search may find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, BLUE_INSTANT_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::MERCHANT_SCROLL };
