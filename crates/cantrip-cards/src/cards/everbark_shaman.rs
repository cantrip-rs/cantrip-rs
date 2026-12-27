use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A Treefolk card" (CR 205.3m): any card with the subtype, a creature or not, the type read through the words of this card's
/// text (CR 612.2).
fn treefolk(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Treefolk))
}

/// "Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle." (CR 701.23, 701.24): any
/// cards with the land type Forest, basic or not; fewer may be found, or none (CR 701.23b).
fn search_for_two_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::forest_cards(select::up_to(2)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, treefolk)),
        search_for_two_forests,
        "{T}, Exile a Treefolk card from your graveyard: Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::EVERBARK_SHAMAN
};
