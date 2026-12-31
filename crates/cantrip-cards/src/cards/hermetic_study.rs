use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has "{T}: This creature deals 1 damage to any target."" (CR 613.1f): the ability is the creature's, so the
/// creature is the source of the damage (CR 113.7, 120.1).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"{T}: This creature deals 1 damage to any target.\"",
    )],
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY])],
    enchant: Some(targets::CREATURE),
    ..oracle::HERMETIC_STUDY
};
