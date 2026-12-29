use cantrip_api::*;
use cantrip_mechanics::{effects, mutate};
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, put a +1/+1 counter on it." (CR 702.140d, 122.1a): the trigger fires when a spell merges with
/// the creature as a result of a resolving mutating creature spell, and the merged permanent has the Egg's abilities (CR 702.140e).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        effects::plus_one_counter_on_this,
        "Whenever this creature mutates, put a +1/+1 counter on it.",
    )],
    ..oracle::MYSTERIOUS_EGG
};
