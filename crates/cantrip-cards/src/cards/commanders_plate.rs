use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "... has protection from each color that's not in your commander's color identity" (CR 702.16a, 903.4): "your" is the
/// Equipment's controller. The identity is that of all their commanders together, wherever those are (CR 903.4a, the
/// 2020-11-10 ruling on two); with no commander there is no protection (CR 903.4f and the ruling), and a colorless one gives
/// all five.
fn protection_from_colors_outside_your_commanders_identity(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(identity) = view.commander_color_identity(view.state().obj(source).controller) else { return };
    for color in Color::ALL {
        if !identity.has(color) {
            chars.protection = chars.protection.with(color);
        }
    }
}

/// "Equip commander {3}" (CR 702.6c): a commander creature you control, a permanent that is a designated commander (CR
/// 903.3d), whoever owns it.
fn commander_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).commander)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        equip_quality(mana("{3}"), &[target(commander_creature_you_control)], "Equip commander {3}"),
        equip(mana("{5}"), "Equip {5}"),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            protection_from_colors_outside_your_commanders_identity,
            "has protection from each color that's not in your commander's color identity.",
        ),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Equipped creature gets +3/+3.").continues(),
    ],
    ..oracle::COMMANDERS_PLATE
};
