use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_object, enchanted_creature_cant_attack, enchanted_creature_cant_block}, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature can't attack or block." (CR 508.1c, 509.1b): the attack and block rules, as on Pacifism.
/// "Enchanted creature has "{2}, Sacrifice this creature: You gain 2 life."" (CR 613.1f, layer 6): the granted ability is the
/// Aura's delayed ability, so it is granted and lost with the Aura. The creature's controller pays it and gains the life (CR 602.2).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    delayed: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::gain_life_amount::<2>, "{2}, Sacrifice this creature: You gain 2 life.")],
    statics: &[static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature has \"{2}, Sacrifice this creature: You gain 2 life.\"")],
    ..oracle::COMPULSORY_REST
};
