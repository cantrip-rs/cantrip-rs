use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, auras_and_equipment_attached_to, equip};
use cantrip_mechanics::statics::grant_delayed_ability;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each Aura and Equipment attached to it" (CR 613.4c, 301.5, 303.4): whoever controls them,
/// this Equipment among them.
fn plus_one_for_each_attached(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = q.state().obj(source).attached_to else { return };
    let bonus = auras_and_equipment_attached_to(q, host) as i32;
    chars.power = chars.power.map(|v| v + bonus);
    chars.toughness = chars.toughness.map(|v| v + bonus);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    // The ward the equipped creature has is that creature's own ability (CR 702.21a, 613.1f).
    delayed: &[ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature has ward {2}."),
        static_ability(Layer::PtModify, attached_object, plus_one_for_each_attached, "Equipped creature gets +1/+1 for each Aura and Equipment attached to it.")
            .continues(),
    ],
    ..oracle::THRAN_POWER_SUIT
};
