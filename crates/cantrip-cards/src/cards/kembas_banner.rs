use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{for_mirrodin, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{2}{W}"), "Equip {2}{W}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_one_plus_one_per_creature_you_control,
        "Equipped creature gets +1/+1 for each creature you control.",
    )],
    ..oracle::KEMBAS_BANNER
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
