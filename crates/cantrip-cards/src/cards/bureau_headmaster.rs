use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

/// "Equip abilities you activate cost {1} less to activate" (CR 601.2f, 602.2b, 702.6): every equip ability this player
/// activates, restricted ones included (the ruling), generic mana only.
fn equip_abilities_you_activate_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.activated_ability(ability).is_some_and(|d| d.equip) { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[
        cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Equipment) }>,
        equip_abilities_you_activate_cost_one_less,
    ],
    ..oracle::BUREAU_HEADMASTER
};
