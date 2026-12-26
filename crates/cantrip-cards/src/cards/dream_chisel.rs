use cantrip_api::*;
use cantrip_mechanics::face_down;
use cantrip_oracle as oracle;

/// "Face-down creature spells you cast cost {1} less to cast" (CR 601.2f, 118.7a, 708.4): a spell cast face down is face down as its
/// total cost is determined. Only the generic part of what it costs to cast face down is reduced, never a morph cost.
fn face_down_creature_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.controller(source) && face_down::creature(q, spell) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[face_down_creature_spells_cost_less], ..oracle::DREAM_CHISEL };
