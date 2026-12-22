use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{1}"), "Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, -1>, "Equipped creature gets +1/-1.")],
    ..oracle::BARBED_BATTERFIST
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
