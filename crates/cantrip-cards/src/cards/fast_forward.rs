use cantrip_api::*;
use cantrip_mechanics::{battlefront, goad};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each opponent you attacked this turn" (CR 601.2f, 118.7a, 508.1):
/// Battlefront's shared distinct-player history count, applied to generic mana only.
fn cheaper(q: &dyn Query, _: ObjectId, you: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(battlefront::opponents_attacked_this_turn(q, you) as u32)
}

/// "Goad all creatures your opponents control." (CR 701.15a): the shared `goad::goad_each_opposing_creature`, as the spell
/// resolves (CR 608.2c).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper],
    spell: spell(&[], goad::goad_each_opposing_creature),
    ..oracle::FAST_FORWARD
};
