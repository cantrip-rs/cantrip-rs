use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_oracle as oracle;

/// "Equipped creature gets +X/+X, where X is its mana value" (CR 613.4c, layer 7c): the mana value of the creature this is attached to,
/// as its characteristics stand in the layers so far (CR 202.3). A token or a creature with no mana cost has mana value 0.
fn plus_x_plus_x_where_x_is_its_mana_value(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = view.state().obj(source).attached_to else { return };
    let x = view.mana_value(host, chars) as i32;
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{4}"), "Equip {4}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_x_plus_x_where_x_is_its_mana_value,
        "Equipped creature gets +X/+X, where X is its mana value.",
    )],
    ..oracle::HEDRON_MATRIX
};
