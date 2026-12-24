use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "Hulk attacks each combat if able.")],
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::plus_one_counter_on_each_other_creature_you_control,
        "Whenever Hulk attacks, put a +1/+1 counter on each other creature you control.",
    )],
    ..oracle::HULK_BRUTAL_BRAWLER
};
