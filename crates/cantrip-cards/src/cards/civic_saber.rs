use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+0 for each of its colors" (CR 613.4c, layer 7c): the colors the creature has as the earlier layers
/// leave them, so a colorless creature gets nothing (CR 105.2c).
fn plus_one_power_for_each_of_its_colors(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let n = chars.colors.iter().count() as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_power_for_each_of_its_colors,
        "Equipped creature gets +1/+0 for each of its colors.",
    )],
    ..oracle::CIVIC_SABER
};
