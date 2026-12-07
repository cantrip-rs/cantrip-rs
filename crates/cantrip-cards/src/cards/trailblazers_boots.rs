use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_nonbasic_landwalk, "Equipped creature has nonbasic landwalk.")],
    ..oracle::TRAILBLAZERS_BOOTS
};
