use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{select, triggers, vanishing};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for an enchantment card?", "Put it onto the battlefield, then shuffle", "Search", "Don't search");

/// "When this creature dies, if it had no time counters on it, you may search your library for an enchantment card, put it onto
/// the battlefield, then shuffle." (CR 701.23, 603.4): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ask_may_search(g, item.controller, item.object, &ASK)? {
        return Ok(());
    }
    find_to_battlefield(g, item.controller, item.object, select::ENCHANTMENT_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_DIES, search, "When this creature dies, if it had no time counters on it, you may search your library for an enchantment card, put it onto the battlefield, then shuffle.")
            .condition(vanishing::had_no_time_counters),
    ],
    ..oracle::LOST_AURAMANCERS
};
