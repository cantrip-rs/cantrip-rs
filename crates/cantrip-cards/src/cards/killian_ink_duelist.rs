use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Spells you cast that target a creature cost {2} less to cast." (CR 601.2f, 115.1): read with the targets announced; one
/// creature among them is enough, and the reduction is made once. Generic mana only (CR 118.7a).
fn your_spells_that_target_a_creature(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, chosen: &[Target]) -> CostDelta {
    let a_creature = |t: &Target| matches!(*t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature));
    if matches!(costed, Costed::Spell(_)) && player == q.controller(source) && chosen.iter().any(a_creature) {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[your_spells_that_target_a_creature],
    ..oracle::KILLIAN_INK_DUELIST
};
