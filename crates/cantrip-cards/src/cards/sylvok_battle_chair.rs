use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{5}{G}{G}"), "Equip {5}{G}{G} ({5}{G}{G}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<4, 4>, "Equipped creature gets +4/+4 and has trample."),
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +4/+4 and has trample."),
    ],
    ..oracle::SYLVOK_BATTLE_CHAIR
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
