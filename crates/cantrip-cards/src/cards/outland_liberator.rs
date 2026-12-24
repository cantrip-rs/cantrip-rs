use cantrip_api::*;
use cantrip_mechanics::effects::{destroy_first_target, sacrifice_to_destroy_artifact_or_enchantment};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        sacrifice_to_destroy_artifact_or_enchantment(1, "{1}, Sacrifice this creature: Destroy target artifact or enchantment."),
        triggered(triggers::THIS_ATTACKS, destroy_first_target, "Whenever this creature attacks, destroy target artifact or enchantment defending player controls.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::FRENZIED_TRAPBREAKER
};

pub static CARD: CardDef = CardDef {
    abilities: &[sacrifice_to_destroy_artifact_or_enchantment(1, "{1}, Sacrifice this creature: Destroy target artifact or enchantment.")],
    back: Some(&BACK),
    ..oracle::OUTLAND_LIBERATOR
};
