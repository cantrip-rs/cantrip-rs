use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::delayed;
use cantrip_mechanics::triggers::THIS_BECOMES_UNATTACHED;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_BECOMES_UNATTACHED, delayed::sacrifice_subject, "Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent."),
        equip(mana("{0}"), "Equip {0}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<3, 2>, "Equipped creature gets +3/+2.")],
    ..oracle::GRAFTED_WARGEAR
};
