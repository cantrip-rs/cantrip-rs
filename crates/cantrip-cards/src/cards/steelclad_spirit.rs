use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::this_can_attack_as_though_it_didnt_have_defender,
        "Whenever an enchantment you control enters, this creature can attack this turn as though it didn't have defender.",
    )],
    ..oracle::STEELCLAD_SPIRIT
};
