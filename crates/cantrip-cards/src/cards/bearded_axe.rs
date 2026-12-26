use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::lands::count_you_control;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each Dwarf, Equipment, and/or Vehicle you control" (CR 613.4c, layer 7c): each permanent counted
/// once, however many of those types it has, the Axe itself among them as an Equipment; "you" is the Axe's controller
/// (CR 109.5). "Dwarf" is read through the words of the Axe's text (CR 612.2).
fn plus_one_plus_one_for_each_dwarf_equipment_or_vehicle_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let dwarf = view.words(source).subtype(Subtype::Dwarf);
    let n = count_you_control(view, source, &|c| {
        c.has_subtype(dwarf) || c.has_subtype(Subtype::Equipment) || c.has_subtype(Subtype::Vehicle)
    });
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_for_each_dwarf_equipment_or_vehicle_you_control,
        "Equipped creature gets +1/+1 for each Dwarf, Equipment, and/or Vehicle you control.",
    )],
    ..oracle::BEARDED_AXE
};
