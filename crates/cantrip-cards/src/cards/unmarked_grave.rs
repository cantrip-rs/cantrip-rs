use cantrip_api::select::{Choice, Part, SelectFn, Verdict, part};
use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A nonlegendary card" (CR 205.4).
fn nonlegendary(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).supertypes.legendary)
}

const NONLEGENDARY: Part = part(&(nonlegendary as SelectFn), 0, "");

/// "Search your library for a nonlegendary card, put that card into your graveyard, then shuffle." (CR 701.23): a search for a
/// quality, so it may find nothing (CR 701.23b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(NONLEGENDARY).called("nonlegendary");
    library::find_to_graveyard(g, item.controller, item.object, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::UNMARKED_GRAVE };
