use cantrip_api::*;
use cantrip_mechanics::chosen_type::enters_choosing_a_creature_type;
use cantrip_oracle as oracle;

/// "Creature spells of the chosen type cost {2} less to cast." (CR 601.2f, 118.7a): every player's creature spells, not only
/// its controller's, judged on the spell's own characteristics as it is cast; the reduction is generic mana only. The type is
/// the one chosen as this artifact entered (CR 614.12a, 607.2d), so with none chosen (a copy that never entered) nothing is
/// of it. Several Incubators each reduce the cost (the 2004-10-04 ruling).
fn creature_spells_of_the_chosen_type_cost_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if !q.chars(spell).is(CardType::Creature) {
        return CostDelta::NONE;
    }
    match q.state().chosen_subtype(q.text_linked(source)) {
        Some(chosen) if q.chars(spell).has_subtype(chosen) => CostDelta::less(2),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    cost_changes: &[creature_spells_of_the_chosen_type_cost_less],
    ..oracle::URZAS_INCUBATOR
};
