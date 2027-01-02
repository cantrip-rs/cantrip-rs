use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, target player discards two cards." (CR 701.9) and "{B}: Regenerate enchanted creature." (CR 701.19a):
/// the regeneration shield is for the creature this Aura is attached to, paid with black mana.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::target_player_discards::<2>, "When this Aura enters, target player discards two cards.")
            .targets(&[targets::PLAYER]),
        ability(cost("{B}"), regenerate::enchanted_creature, "{B}: Regenerate enchanted creature."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::STRANDS_OF_UNDEATH
};
