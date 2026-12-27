use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects::damage_target_and_you;
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Equipment: the ETB trigger deals 2 damage to any target and 1 to you (CR 603.1, 120.3, 119.3); the equipped creature
/// gets +1/+0 and has menace (CR 613.1f, 613.4c, 702.111a); Equip {2} (CR 702.6a, 601.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, damage_target_and_you::<2, 1>, "When this Equipment enters, it deals 2 damage to any target and 1 damage to you.").targets(&[targets::ANY]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature gets +1/+0 and has menace."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has menace.").continues(),
    ],
    ..oracle::DAREDEVILS_BILLY_CLUB
};
