use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{1}{W}"), "Equip {1}{W} ({1}{W}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<0, 1>, "Equipped creature gets +0/+1.")],
    ..oracle::GOLDWARDENS_HELM
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
