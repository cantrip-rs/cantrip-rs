use cantrip_api::*;
use cantrip_mechanics::{battlefront, effects};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each opponent you attacked this turn" (CR 601.2f, 118.7a, 508.1):
/// Battlefront's shared distinct-player history count, applied to generic mana only.
fn cheaper(q: &dyn Query, _: ObjectId, you: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(battlefront::opponents_attacked_this_turn(q, you) as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper],
    spell: spell(&[], effects::untap_attackers_then_add_combat_and_main_phases),
    ..oracle::OWN_THE_DAY
};
