use cantrip_api::*;
use cantrip_mechanics::effects::{self, may_put_a_minus_one_counter_on_target};
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a -1/-1 counter on target creature. {B}, Sacrifice this creature: Destroy target
/// creature that has a -1/-1 counter on it" (CR 122, 701.8, 608.2b): the counter is asked for on resolution too, as the target's
/// legality.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_put_a_minus_one_counter_on_target,
            "When this creature enters, you may put a -1/-1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{B}").and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{B}, Sacrifice this creature: Destroy target creature that has a -1/-1 counter on it.",
        )
        .targets(&[targets::CREATURE_WITH_A_MINUS_ONE_COUNTER]),
    ],
    ..oracle::BANEWHIP_PUNISHER
};
