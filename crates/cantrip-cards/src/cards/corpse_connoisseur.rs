use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_graveyard};
use cantrip_mechanics::{select, triggers, unearth};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a creature card?", "Put it into your graveyard, then shuffle", "Search", "Don't search");

/// "When this creature enters, you may search your library for a creature card, put that card into your graveyard, then shuffle."
/// (CR 603.2, 701.23): asked first, so a declined search shuffles nothing (the same ask as Cynical Loner).
fn may_search_creature_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_graveyard(g, item.controller, item.object, select::CREATURE_CARD)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_search_creature_to_graveyard,
            "When this creature enters, you may search your library for a creature card, put that card into your graveyard, then shuffle.",
        ),
        unearth::ability(mana("{3}{B}"), "Unearth {3}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::CORPSE_CONNOISSEUR
};
