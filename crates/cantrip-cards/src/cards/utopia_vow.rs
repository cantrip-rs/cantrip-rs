use cantrip_api::*;
use cantrip_mechanics::{
    attach::{attached_object, enchanted_creature_cant_attack, enchanted_creature_cant_block},
    statics::grant_delayed_ability,
    targets,
};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        grant_delayed_ability,
        "Enchanted creature has \"{T}: Add one mana of any color.\"",
    )],
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    ..oracle::UTOPIA_VOW
};
