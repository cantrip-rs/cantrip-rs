use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Sacrifice three Spirits" (CR 701.21a, 205.3m): any permanent with the Spirit subtype, this one too, the creature type read
/// through the source's words (CR 612.2).
fn a_spirit(q: &dyn Query, me: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(me.source).subtype(Subtype::Spirit))
}

/// "A legendary Spirit permanent card" (CR 205.4a), which may be left unfound (CR 701.23b).
const LEGENDARY_SPIRIT_PERMANENT: Selection =
    Selection::of(select::up_to(1), &[select::LEGENDARY, select::subtype_card(Subtype::Spirit), select::PERMANENT_CARD]).called("legendary Spirit permanent");

/// "Search your library for a legendary Spirit permanent card, put it onto the battlefield, then shuffle" (CR 701.23).
fn search_legendary_spirit_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, LEGENDARY_SPIRIT_PERMANENT, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(3, a_spirit)),
        search_legendary_spirit_to_battlefield,
        "{T}, Sacrifice three Spirits: Search your library for a legendary Spirit permanent card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::LIFESPINNER
};
