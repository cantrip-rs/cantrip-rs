use cantrip_api::*;
use cantrip_mechanics::{copy, triggers, vanishing};
use cantrip_oracle as oracle;

/// "When this creature dies, if it had no time counters on it, create two tokens that are copies of it." (CR 603.4, 707.2, 111.1):
/// both copies are made at once, of Chronozoa as it last was on the battlefield (CR 608.2h).
fn create_two_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copies_of_it(g, item, 2, |_, values| values)
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_DIES, create_two_copies, "When this creature dies, if it had no time counters on it, create two tokens that are copies of it.")
            .condition(vanishing::had_no_time_counters),
    ],
    ..oracle::CHRONOZOA
};
