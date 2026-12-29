use cantrip_api::*;
use cantrip_mechanics::devotion;
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is your devotion to white" (CR 601.2f, 118.7a, 700.5): generic mana alone, X counted as the
/// total cost is determined, when the spell itself is no permanent. The color word is read through the spell's text (CR 612).
fn less_by_devotion_to_white(q: &dyn Query, spell: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(devotion::devotion(q, player, q.words(spell).color(Color::White)))
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_devotion_to_white],
    ..oracle::DAYBREAK_CHIMERA
};
