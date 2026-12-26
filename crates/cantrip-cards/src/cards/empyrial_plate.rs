use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each card in your hand" (CR 613.4c, layer 7c): "your" is the Equipment's controller (CR 109.5),
/// and the hand is counted whenever characteristics are computed, so it follows the hand as it changes.
fn plus_one_plus_one_for_each_card_in_your_hand(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = view.state().zone(Zone::hand(view.controller(source))).len() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_for_each_card_in_your_hand,
        "Equipped creature gets +1/+1 for each card in your hand.",
    )],
    ..oracle::EMPYRIAL_PLATE
};
