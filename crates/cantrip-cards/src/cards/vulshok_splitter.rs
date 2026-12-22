use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{2}{R}"), "Equip {2}{R} ({2}{R}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::VULSHOK_SPLITTER
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
