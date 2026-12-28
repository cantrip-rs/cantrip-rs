use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{4}"), "Equip {4}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_one_plus_one_per_creature_you_control,
        "Equipped creature gets +1/+1 for each creature you control.",
    )],
    ..oracle::PENNON_BLADE
};
