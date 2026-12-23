use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a permanent" (CR 603.2c, 701.21a): each permanent sacrificed is its own trigger, Juri's own sacrifice
/// included (CR 603.10a), which finds no Juri to put the counter on (CR 400.7).
///
/// "When Juri dies" (CR 113.7a, 608.2h): the power is the one Juri last had on the battlefield, counters included.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_A_PERMANENT,
            effects::plus_one_counter_on_this,
            "Whenever you sacrifice a permanent, put a +1/+1 counter on Juri.",
        ),
        triggered(triggers::THIS_DIES, fight::this_deals_its_power_to_first_target, "When Juri dies, it deals damage equal to its power to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::JURI_MASTER_OF_THE_REVUE
};
