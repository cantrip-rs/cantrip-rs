use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{have_flying_and_haste, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{3}{R}{R}"), "Equip {3}{R}{R} ({3}{R}{R}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has flying and haste."),
        static_ability(Layer::Ability, attached_object, have_flying_and_haste, "Equipped creature gets +2/+2 and has flying and haste."),
    ],
    ..oracle::DRAGONWING_GLIDER
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
