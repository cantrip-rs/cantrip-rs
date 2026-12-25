use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Curse card?",
    "Put it onto the battlefield attached to the target player, then shuffle",
    "Search",
    "Don't search",
);

/// "A Curse card", which may be left unfound (CR 701.23b).
const CURSE_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Curse)]).called("Curse");

/// "You may search your library for a Curse card, put it onto the battlefield attached to target player, then shuffle" (CR 701.23,
/// 303.4f): under your control, whoever it enchants. A Curse that can't enchant that player stays in the library (CR 303.4i).
fn may_search_for_a_curse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    if library::ask_may_search(g, you, item.object, &ASK)? {
        for curse in library::search(g, you, you, item.object, SearchDestination::Battlefield, CURSE_CARD)? {
            g.put_onto_battlefield_attached_to_player(curse, you, player)?;
        }
        g.shuffle(you);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        may_search_for_a_curse,
        "When this creature dies, you may search your library for a Curse card, put it onto the battlefield attached to target player, then shuffle.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BITTERHEART_WITCH
};
