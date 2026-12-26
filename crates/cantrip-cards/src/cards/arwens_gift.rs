use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if you control two or more legendary creatures" (CR 601.2f): judged once, as the total
/// cost is determined, and generic mana only (CR 118.7a); losing the creatures afterwards changes nothing paid.
fn less_with_two_legends(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let legends = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.chars(id).is(CardType::Creature) && q.chars(id).supertypes.legendary && q.controller(id) == player)
        .count();
    if legends >= 2 { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Scry 2, then draw two cards." (CR 701.22a, 121.1).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::scry_then_draw_two::<2>),
    own_cost_changes: &[less_with_two_legends],
    ..oracle::ARWENS_GIFT
};
