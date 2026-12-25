use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_hand};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Forest card?",
    "Put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "Whenever this creature deals damage to an opponent, you may search your library for a Forest card, reveal that card, put it into
/// your hand, then shuffle" (CR 701.23): any damage this creature deals to an opponent counts, in combat or not. Asked first; a
/// declined search shuffles nothing.
fn search_for_a_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_hand(g, item.controller, item.object, select::FOREST_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        search_for_a_forest,
        "Whenever this creature deals damage to an opponent, you may search your library for a Forest card, reveal that card, put it into your hand, then shuffle.",
    )],
    ..oracle::HUNTING_CHEETAH
};
