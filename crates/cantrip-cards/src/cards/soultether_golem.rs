use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS, vanishing};
use cantrip_oracle as oracle;

/// "Whenever another creature you control enters, put a time counter on this creature" (CR 603.1, 122.1): one for each
/// creature, so this is not batched - each creature that enters makes its own trigger.
pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<1>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            effects::counters_on_self::<{ CounterKind::Time as usize }, 1>,
            "Whenever another creature you control enters, put a time counter on this creature.",
        ),
    ],
    ..oracle::SOULTETHER_GOLEM
};
