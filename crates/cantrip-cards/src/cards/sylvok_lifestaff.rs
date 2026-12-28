use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::ATTACHED_CREATURE_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ATTACHED_CREATURE_DIES, effects::gain_life_amount::<3>, "Whenever equipped creature dies, you gain 3 life."),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0.")],
    ..oracle::SYLVOK_LIFESTAFF
};
