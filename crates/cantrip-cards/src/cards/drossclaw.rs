use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        triggered(EQUIPPED_CREATURE_ATTACKS, effects::each_opponent_loses_1_life, "Whenever equipped creature attacks, each opponent loses 1 life."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    ..oracle::DROSSCLAW
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
