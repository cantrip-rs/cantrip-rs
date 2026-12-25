use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EQUIPPED_CREATURE_ATTACKS, effects::venture_into_the_dungeon, "Whenever equipped creature attacks, venture into the dungeon."),
        attach::equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    ..oracle::DELVERS_TORCH
};
