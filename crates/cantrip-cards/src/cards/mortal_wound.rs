use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ENCHANTED_CREATURE_DEALT_DAMAGE};
use cantrip_oracle as oracle;

/// "When enchanted creature is dealt damage, destroy it." (CR 120.2, 603.2c, 701.8a): any damage dealt to the creature this Aura
/// enchants, combat or not, lethal or not, destroys that creature, even if the Aura has left the battlefield by then.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ENCHANTED_CREATURE_DEALT_DAMAGE,
        effects::destroy_subject,
        "When enchanted creature is dealt damage, destroy it.",
    )],
    ..oracle::MORTAL_WOUND
};
