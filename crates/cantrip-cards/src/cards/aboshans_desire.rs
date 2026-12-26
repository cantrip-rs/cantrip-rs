use cantrip_api::*;
use cantrip_mechanics::statics::{attached_creature_with_threshold, have_flying, have_shroud};
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c): "your graveyard" is that of the Aura's controller, whoever controls the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature has flying."),
        static_ability(
            Layer::Ability,
            attached_creature_with_threshold,
            have_shroud,
            "Threshold \u{2014} Enchanted creature has shroud as long as there are seven or more cards in your graveyard.",
        ),
    ],
    ..oracle::ABOSHANS_DESIRE
};
