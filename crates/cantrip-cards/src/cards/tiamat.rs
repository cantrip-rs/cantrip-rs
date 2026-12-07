use cantrip_api::select::{part, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::library::{find_to_hand, object_names};
use cantrip_mechanics::select::{self, up_to, Part, Selection, DIFFERENT_NAMES};
use cantrip_mechanics::triggers::{if_you_cast_it, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Not named Tiamat" (CR 201.2a): a card none of whose names is Tiamat, as it is in the library.
fn not_named_tiamat(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !object_names(q, card).contains(&"Tiamat"))
}

const NOT_NAMED_TIAMAT: Part = part(&(not_named_tiamat as SelectFn), 0, "not named Tiamat");

/// "Up to five Dragon cards not named Tiamat that each have different names": a Dragon card is a card with the creature type
/// Dragon, read through the words of this text (CR 612); the search may find fewer (CR 701.23b).
const DRAGONS: Selection = Selection::of(up_to(5), &[select::subtype_card(Subtype::Dragon), NOT_NAMED_TIAMAT, DIFFERENT_NAMES]).called("Dragon");

/// "When Tiamat enters, if you cast it, search your library for up to five Dragon cards not named Tiamat that each have different
/// names, reveal them, put them into your hand, then shuffle." (CR 701.23, 701.20, 701.24a, 603.4, 201.2b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, DRAGONS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "When Tiamat enters, if you cast it, search your library for up to five Dragon cards not named Tiamat that each have different names, reveal them, put them into your hand, then shuffle.",
    )
    .condition(if_you_cast_it)],
    ..oracle::TIAMAT
};
