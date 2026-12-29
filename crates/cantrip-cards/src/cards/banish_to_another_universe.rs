use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Affinity for historic permanents" (CR 702.41a, 700.6): this spell costs {1} less to cast for each artifact, legendary, and/or
/// Saga permanent you control, a permanent that is more than one of them counted once.
fn for_historic_permanents(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.permanents_of(player).into_iter().filter(|&id| triggers::is_historic(q, id)).count() as u32)
}

/// "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield"
/// (CR 610.3, 603.1): as Hieromancer's Cage, the card returns when the enchantment leaves; if it has left before this resolves,
/// nothing is exiled (CR 610.3b).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[for_historic_permanents],
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::BANISH_TO_ANOTHER_UNIVERSE
};
