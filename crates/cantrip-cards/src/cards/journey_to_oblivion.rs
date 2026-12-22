use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the
/// battlefield" (CR 610.3, 603.1): the same effect as Banishing Light's.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_in_your_party],
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::JOURNEY_TO_OBLIVION
};
