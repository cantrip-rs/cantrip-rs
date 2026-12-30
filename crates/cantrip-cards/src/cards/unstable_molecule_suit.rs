use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::statics::{have_indestructible, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Equip commander" (CR 702.6c, 903.3d): a creature you control that is a designated commander, whoever owns it.
fn commander_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).commander)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        equip_quality(mana("{2}"), &[target(commander_creature_you_control)], "Equip commander {2}"),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_indestructible, "Equipped creature gets +2/+2 and has indestructible."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has indestructible.").continues(),
    ],
    ..oracle::UNSTABLE_MOLECULE_SUIT
};
