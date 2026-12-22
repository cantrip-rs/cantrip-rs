use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select::{up_to, Part, Selection};
use cantrip_oracle as oracle;

fn named_newt_or_cauldron(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let names = library::object_names(q, card);
        names.contains(&"Festering Newt") || names.contains(&"Bubbling Cauldron")
    })
}

/// "A card named Festering Newt or Bubbling Cauldron" (CR 201.2a): a card with either name, as it is in the library.
const NAMED_NEWT_OR_CAULDRON: Part = part(&(named_newt_or_cauldron as SelectFn), 0, "");

/// One such card, or none: a search for a quality may find nothing (CR 701.23b).
const NEWT_OR_CAULDRON_CARD: Selection = Selection::of(up_to(1), &[NAMED_NEWT_OR_CAULDRON]).called("card named Festering Newt or Bubbling Cauldron");

/// "Search your library for a card named Festering Newt or Bubbling Cauldron, put it onto the battlefield tapped, then shuffle."
/// (CR 701.23): the controller's own library, shuffled whether or not a card is found.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, NEWT_OR_CAULDRON_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        fetch,
        "{2}, {T}: Search your library for a card named Festering Newt or Bubbling Cauldron, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::BOGBREW_WITCH
};
