use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_oracle as oracle;

/// "... has first strike, trample, and haste" (CR 702.7, 702.19, 702.10, layer 6): all three in the one layer-6 effect.
fn have_first_strike_trample_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::FirstStrike).with(Keyword::Trample).with(Keyword::Haste);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_first_strike_trample_and_haste,
        "Equipped creature has first strike, trample, and haste.",
    )],
    ..oracle::CHARIOT_OF_VICTORY
};
