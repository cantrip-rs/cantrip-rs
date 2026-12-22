use cantrip_api::*;
use cantrip_mechanics::library::find_to_battlefield;
use cantrip_mechanics::select::{subtype_card, up_to, Selection, PERMANENT_CARD};
use cantrip_oracle as oracle;

/// "Search your library for a Merfolk permanent card, put it onto the battlefield, then shuffle" (CR 701.23): a Merfolk instant or
/// sorcery is no permanent card (CR 110.4a), and "Merfolk" is read through the Seahunter's words (CR 612.2).
const MERFOLK_PERMANENT_CARD: Selection = Selection::of(up_to(1), &[subtype_card(Subtype::Merfolk), PERMANENT_CARD]).called("Merfolk permanent");

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        |g, item| find_to_battlefield(g, item.controller, item.object, MERFOLK_PERMANENT_CARD, false).map(|_| ()),
        "{3}, {T}: Search your library for a Merfolk permanent card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::SEAHUNTER
};
