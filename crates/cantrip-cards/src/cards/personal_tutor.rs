use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A sorcery card" (CR 205.2a), as the card is in the library.
fn sorcery(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Sorcery))
}

const SORCERY_CARD: Selection = Selection::of(select::up_to(1), &[select::part(&(sorcery as SelectFn), 0, "")]).called("sorcery");

/// "Search your library for a sorcery card, reveal it, then shuffle and put that card on top." The search may find nothing (CR
/// 701.23b), and the library is shuffled either way.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, SORCERY_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::PERSONAL_TUTOR };
