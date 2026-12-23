use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you scry, put a +1/+1 counter on target creature" (CR 603.2): the target is chosen as the trigger goes on the stack,
/// and a target no longer legal gets nothing (CR 608.2b). "{4}{G}{U}: Scry 2" is the scry every scry ability does.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SCRY,
            effects::plus_one_counters_on_target::<1>,
            "Whenever you scry, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        ability(cost("{4}{G}{U}"), effects::scry_two, "{4}{G}{U}: Scry 2."),
    ],
    ..oracle::ARWEN_UND_MIEL
};
