use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature you control with power 4 or greater" (CR 601.2f, 118.7a): counted once, as
/// the total cost is determined, generic mana only, {X} included.
fn less_for_each_big_creature(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(ferocious::count(q, player) as u32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays_x),
    own_cost_changes: &[less_for_each_big_creature],
    ..oracle::SPECTRAL_DENIAL
};
