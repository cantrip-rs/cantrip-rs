use cantrip_api::*;
use cantrip_mechanics::{bushido, statics::{attacks_each_combat_if_able, itself}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)")],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ..oracle::BATTLE_MAD_RONIN
};
