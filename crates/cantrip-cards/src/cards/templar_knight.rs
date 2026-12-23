use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Five untapped attacking creatures you control named Templar Knight" (CR 506.4, 201.2): each is attacking as the cost is paid. Their
/// vigilance is what leaves them untapped. No {T} is in the cost, so summoning sickness stops none of them (CR 302.6).
fn untapped_attacking_templar_knight_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller
        && !q.obj(id).tapped
        && targets::attacking_creature_filter(q, asker, Target::Object(id))
        && library::object_names(q, id).contains(&"Templar Knight")
}

/// "A legendary artifact card" (CR 205.4a), which may be left unfound (CR 701.23b).
const LEGENDARY_ARTIFACT_CARD: Selection = Selection::of(select::up_to(1), &[select::LEGENDARY, select::ARTIFACT]).called("legendary artifact");

/// "Search your library for a legendary artifact card, put it onto the battlefield, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, LEGENDARY_ARTIFACT_CARD, false)?;
    Ok(())
}

/// "A deck can have any number of cards named Templar Knight" is a deck-construction rule (CR 100.2a), not an ability: it is in
/// no game and no line of code here.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(tap_untapped(5, untapped_attacking_templar_knight_you_control)),
        search,
        "{W}, Tap five untapped attacking creatures you control named Templar Knight: Search your library for a legendary artifact card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::TEMPLAR_KNIGHT
};
