use cantrip_api::*;
use cantrip_mechanics::{
    attach::{enchanted_creature_cant_attack, enchanted_creature_cant_block, enchanted_permanent_cant_activate},
    effects, targets, triggers,
};
use cantrip_oracle as oracle;

/// "If enchanted creature's power is 4 or greater": checked as the end step begins and again as the ability resolves (CR 603.4).
fn enchanted_creature_has_power_4_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    q.attached_to(asker.source).is_some_and(|creature| q.chars(creature).power.is_some_and(|power| power >= 4))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    activation_rules: &[enchanted_permanent_cant_activate],
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::destroy_this,
        "At the beginning of the end step, if enchanted creature's power is 4 or greater, destroy this Aura.",
    )
    .condition(enchanted_creature_has_power_4_or_greater)],
    ..oracle::ARACHNUS_WEB
};
