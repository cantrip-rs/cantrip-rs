use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, auras_and_equipment_attached_to};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Equip abilities you activate that target enchanted creature cost {3} less to activate. Aura spells you cast that target
/// enchanted creature cost {3} less to cast." (CR 601.2f, 602.2b): read with the targets announced, taking off generic mana
/// only (CR 118.7a). "You" is this Aura's controller, whoever controls the creature. Reconfigure is not an equip ability, and
/// this Aura's own spell is not reduced, since it is not yet on the battlefield (the rulings, 2024-03-08).
fn costs_three_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Some(host) = q.attached_to(source) else { return CostDelta::NONE };
    if player != q.controller(source) || !targets.contains(&Target::Object(host)) {
        return CostDelta::NONE;
    }
    let reduced = matches!(costed, Costed::Ability(_, ability, _) if q.activated_ability(ability).is_some_and(|d| d.equip))
        || matches!(costed, Costed::Spell(spell) if q.chars(spell).has_subtype(Subtype::Aura));
    if reduced { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Gets +2/+2 for each Aura and Equipment attached to it" (CR 613.4c), whoever controls them, this Aura among them.
fn plus_two_for_each_attached(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = q.state().obj(source).attached_to else { return };
    let bonus = 2 * auras_and_equipment_attached_to(q, host) as i32;
    chars.power = chars.power.map(|v| v + bonus);
    chars.toughness = chars.toughness.map(|v| v + bonus);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    cost_changes: &[costs_three_less],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_two_for_each_attached, "Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.")],
    ..oracle::STRONG_BACK
};
