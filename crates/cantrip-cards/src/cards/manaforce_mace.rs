use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Domain — Equipped creature gets +1/+1 for each basic land type among lands you control" (CR 305.6, 613.4c, layer 7c): the basic
/// land types among the lands the Mace's controller controls, counted as the earlier layers leave them.
fn plus_one_plus_one_for_each_basic_land_type_among_lands_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = domain::count_in_layers(view, view.controller(source)) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_for_each_basic_land_type_among_lands_you_control,
        "Domain — Equipped creature gets +1/+1 for each basic land type among lands you control.",
    )],
    ..oracle::MANAFORCE_MACE
};
