use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, auras_and_equipment_attached_to};
use cantrip_mechanics::replacements::{damage_to_you, dealt_to_the_attached_creature_instead};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 for each Aura and Equipment attached to it" (CR 613.4c, 301.5, 303.4): every Aura and Equipment on the
/// battlefield attached to the creature this Aura is attached to - this Aura among them - judged on what the earlier layers made each
/// permanent (an animated Equipment still counts, and one that stopped being an Equipment does not).
fn plus_two_for_each_aura_and_equipment_attached(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = q.state().obj(source).attached_to else { return };
    let attached = auras_and_equipment_attached_to(q, host);
    let bonus = 2 * attached as i32;
    chars.power = chars.power.map(|v| v + bonus);
    chars.toughness = chars.toughness.map(|v| v + bonus);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_two_for_each_aura_and_equipment_attached,
        "Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.",
    )],
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_you,
        dealt_to_the_attached_creature_instead,
        "the damage is dealt to enchanted creature instead",
    )],
    ..oracle::WITH_GREAT_POWER
};
