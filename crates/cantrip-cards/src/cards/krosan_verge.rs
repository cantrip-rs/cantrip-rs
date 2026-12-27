use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::library::find_to_battlefield;
use cantrip_mechanics::mana;
use cantrip_mechanics::select::{self, Selection};
use cantrip_oracle as oracle;

/// "A Forest card and a Plains card" (CR 701.23, 205.3i): one of each. A card of both kinds may fill either place; a card of
/// neither can't be taken. Each subtype is read through the words of the asking text (CR 612.2).
const FOREST_AND_PLAINS: Selection =
    select::one_card_of_each_subtype::<{ sub(Subtype::Forest) }, { sub(Subtype::Plains) }>("Forest and Plains");

/// "Search your library for a Forest card and a Plains card, put them onto the battlefield tapped, then shuffle" (CR 701.23): the
/// cards found, one of each kind, may be fewer than two (CR 701.23b), and the library is shuffled either way.
fn search_forest_and_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, FOREST_AND_PLAINS, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            search_forest_and_plains,
            "{2}, {T}, Sacrifice this land: Search your library for a Forest card and a Plains card, put them onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::KROSAN_VERGE
};
