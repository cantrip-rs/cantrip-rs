use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control seven or more permanents" as an intervening if (CR 603.4): counted when the upkeep trigger would trigger and
/// again on resolution (the Automaton itself is one of them).
fn you_control_seven_or_more_permanents(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).len() >= 7
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, if you control seven or more permanents, return this creature to its owner's hand." (CR 603.4)
        triggered(triggers::YOUR_UPKEEP, effects::return_this_to_hand, "At the beginning of your upkeep, if you control seven or more permanents, return this creature to its owner's hand.")
            .condition(you_control_seven_or_more_permanents),
    ],
    ..oracle::COMPLEX_AUTOMATON
};
