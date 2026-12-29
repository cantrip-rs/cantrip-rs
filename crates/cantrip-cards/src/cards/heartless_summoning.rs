use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {2} less to cast." (CR 601.2f, 118.7a).
fn your_creature_spells_cost_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 2)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[your_creature_spells_cost_two_less],
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_pt::<-1, -1>, "Creatures you control get -1/-1.")],
    ..oracle::HEARTLESS_SUMMONING
};
