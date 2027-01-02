use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

/// "Activated abilities of Equipment you control that target this creature cost {1} less to activate." (CR 601.2f, 602.2b,
/// 118.7a): the targets are announced before the total cost is determined (CR 601.2c). "Equipment" is read through this
/// creature's words (CR 612).
fn equipment_abilities_that_target_this_cost_one_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Ability(equipment, ..) = costed else { return CostDelta::NONE };
    let word = q.words(source).subtype(Subtype::Equipment);
    if q.is_on_battlefield(equipment)
        && q.controller(equipment) == q.controller(source)
        && q.chars(equipment).has_subtype(word)
        && targets.contains(&Target::Object(source))
    {
        CostDelta::less(1)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[
        cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Equipment) }>,
        equipment_abilities_that_target_this_cost_one_less,
    ],
    ..oracle::BLADEGRAFT_ASPIRANT
};
