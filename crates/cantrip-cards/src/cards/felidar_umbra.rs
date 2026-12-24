use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{1}{W}"), attach::attach_to_target, "{1}{W}: Attach this Aura to target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_lifelink, "Enchanted creature has lifelink.")],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::FELIDAR_UMBRA
};
