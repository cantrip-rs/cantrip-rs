use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::attacking_creature_you_control_dies),
        effects::return_what_it_became_to_hand,
        "Whenever an attacking creature you control dies, return that card to its owner's hand.",
    )],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "Ares attacks each combat if able.")],
    ..oracle::ARES_GOD_OF_WAR
};
