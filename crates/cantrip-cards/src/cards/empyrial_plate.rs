use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_one_plus_one_per_card_in_your_hand,
        "Equipped creature gets +1/+1 for each card in your hand.",
    )],
    ..oracle::EMPYRIAL_PLATE
};
