use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "RemoveACounter",
    "remove a +1/+1 counter from it?",
    "If you do, search your library for a basic land card, put it onto the battlefield tapped, then shuffle",
    "Remove a counter",
    "Keep it",
);

/// "You may remove a +1/+1 counter from it. If you do, search your library for a basic land card, put it onto the battlefield tapped,
/// then shuffle" (CR 122.1, 608.2c, 701.23): the counter is removed as the ability resolves, and the search happens only if one was: it
/// triggers with no counter left too, and then does nothing.
fn remove_a_counter_to_fetch_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    if g.remove_counters(item.object, CounterKind::PlusOne, 1) == 0 {
        return Ok(());
    }
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

/// "This creature enters with two +1/+1 counters on it" (CR 614.1c, 122.1). Vanguard Species (CR 207.2c ability word) is printed.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        remove_a_counter_to_fetch_a_basic_land,
        "Vanguard Species \u{2014} Whenever this creature attacks, you may remove a +1/+1 counter from it. If you do, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::PURESTRAIN_GENESTEALER
};
