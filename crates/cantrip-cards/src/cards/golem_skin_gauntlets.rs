use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equipment_count_attached_to};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+0 for each Equipment attached to it" (CR 613.4c, layer 7c): this one among them.
fn plus_one_power_for_each_equipment_attached_to_it(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = view.state().obj(source).attached_to else { return };
    let n = equipment_count_attached_to(view, host) as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_power_for_each_equipment_attached_to_it,
        "Equipped creature gets +1/+0 for each Equipment attached to it.",
    )],
    ..oracle::GOLEM_SKIN_GAUNTLETS
};
