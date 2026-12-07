use cantrip_api::*;
use cantrip_mechanics::attach::equipped_creature_cant_be_blocked;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature can't be blocked." (CR 509.1b) is `attach::equipped_creature_cant_be_blocked` read for an Aura: a rule of
/// the Aura's attachment, not an ability the creature gains. "Whenever enchanted creature attacks, scry 1." (CR 603.2, 701.22a)
/// is the Aura controller's scry, whoever controls the attacker.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[equipped_creature_cant_be_blocked],
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
        |g, item| effects::scry(g, item, 1),
        "Whenever enchanted creature attacks, scry 1.",
    )],
    ..oracle::AQUEOUS_FORM
};
