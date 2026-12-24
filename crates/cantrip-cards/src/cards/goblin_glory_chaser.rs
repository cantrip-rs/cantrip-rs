use cantrip_api::*;
use cantrip_mechanics::{renown, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)")],
    statics: &[static_ability(
        Layer::Ability,
        renown::itself_while_renowned,
        statics::have_menace,
        "As long as this creature is renowned, it has menace. (It can't be blocked except by two or more creatures.)",
    )],
    ..oracle::GOBLIN_GLORY_CHASER
};
