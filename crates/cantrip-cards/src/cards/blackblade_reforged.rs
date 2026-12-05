use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::lands::count_you_control;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each land you control" (CR 613.4c, layer 7c): "you" is the Equipment's controller
/// (CR 109.5), whoever controls the creature (CR 301.5d), the lands counted as the earlier layers made them, the other
/// players' not among them.
fn plus_one_plus_one_per_land_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let lands = count_you_control(view, source, &|c| c.is(CardType::Land));
    chars.power = chars.power.map(|v| v + lands);
    chars.toughness = chars.toughness.map(|v| v + lands);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Equip legendary creature {3}" (CR 702.6c): a legendary creature you control, checked as it is activated and as it
        // resolves only (the ruling).
        equip_quality(mana("{3}"), &[targets::LEGENDARY_CREATURE_YOU_CONTROL], "Equip legendary creature {3}"),
        equip(mana("{7}"), "Equip {7}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_one_plus_one_per_land_you_control, "Equipped creature gets +1/+1 for each land you control.")],
    ..oracle::BLACKBLADE_REFORGED
};
