use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{have_double_strike, permanent_whose_ability_you_activate};
use cantrip_oracle as oracle;

/// "Equip abilities you activate of other Equipment cost {1} less to activate" (CR 601.2f, 602.2b): generic mana only (CR 118.7a),
/// whether or not the War-Whip is attached to anything. Its own equip ability costs the full amount, and reconfigure is not an
/// equip ability (the rulings).
fn equip_abilities_of_other_equipment_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    let of_other_equipment = permanent_whose_ability_you_activate(q, source, player, costed)
        .is_some_and(|permanent| permanent != source && q.chars(permanent).has_subtype(Subtype::Equipment));
    if of_other_equipment && q.activated_ability(ability).is_some_and(|d| d.equip) { CostDelta::less(1) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{3}{R}{W}"), "Equip {3}{R}{W}")],
    // "Equip abilities you activate of other Equipment cost {1} less to activate."
    cost_changes: &[equip_abilities_of_other_equipment_cost_one_less],
    statics: &[static_ability(Layer::Ability, attached_object, have_double_strike, "Equipped creature has double strike.")],
    ..oracle::BLADEHOLD_WAR_WHIP
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
