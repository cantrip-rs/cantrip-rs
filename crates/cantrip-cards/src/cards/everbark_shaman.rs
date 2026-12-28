use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "A Treefolk card" (CR 205.3m): any card with the subtype, a creature or not, the type read through the words of this card's
/// text (CR 612.2).
fn treefolk(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Treefolk))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, treefolk)),
        lands::search_for_up_to_two_forests_tapped,
        "{T}, Exile a Treefolk card from your graveyard: Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::EVERBARK_SHAMAN
};
