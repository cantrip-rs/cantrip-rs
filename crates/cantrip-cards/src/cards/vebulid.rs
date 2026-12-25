use cantrip_api::*;
use cantrip_mechanics::{delayed, effects::{enters_with_a_counter, may_put_a_counter_on_this}, triggers::{THIS_ATTACKS_OR_BLOCKS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it" (CR 122.1, 614.1c): the counter is there as it enters, so it is a 1/1.
/// "At the beginning of your upkeep, you may put a +1/+1 counter on this creature": the counter is optional, so a player who
/// declines adds none, and it cannot be added later (ruling 2004-10-04).
/// "When this creature attacks or blocks, destroy it at end of combat" (CR 508.1, 509.3b, 603.7): the Vebulid is destroyed.
const DESTROY_AT_END_OF_COMBAT: &str = "When this creature attacks or blocks, destroy it at end of combat.";

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
        ),
        triggered(THIS_ATTACKS_OR_BLOCKS, delayed::at_end_of_combat_about_this, DESTROY_AT_END_OF_COMBAT),
    ],
    delayed: &[delayed::destroy_that_at_end_of_combat("Destroy it at end of combat.")],
    ..oracle::VEBULID
};
