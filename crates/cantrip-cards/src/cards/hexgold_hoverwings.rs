use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{equipped_creatures_you_control, have_flying, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{2}{W}"), "Equip {2}{W}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying."),
        static_ability(Layer::PtModify, equipped_creatures_you_control, plus_pt::<1, 0>, "Creatures you control that are equipped get +1/+0."),
    ],
    ..oracle::HEXGOLD_HOVERWINGS
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
