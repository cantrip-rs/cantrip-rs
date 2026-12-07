use cantrip_api::*;
use cantrip_mechanics::cost_reduction::spells_you_cast;
use cantrip_oracle as oracle;

/// "Enchantment spells you cast cost {1} less to cast" (CR 601.2f, 118.7a).
fn enchantment_spells_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    spells_you_cast(q, source, player, costed, CardType::Enchantment, 1)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[enchantment_spells_cost_1_less],
    ..oracle::JUKAI_NATURALIST
};
