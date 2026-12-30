use cantrip_api::*;
use cantrip_mechanics::{affinity, exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield"
/// (CR 610.3, 603.1): as Hieromancer's Cage, the card returns when the enchantment leaves; if it has left before this resolves,
/// nothing is exiled (CR 610.3b).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_historic_permanents],
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::BANISH_TO_ANOTHER_UNIVERSE
};
