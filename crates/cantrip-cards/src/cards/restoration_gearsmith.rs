use cantrip_api::*;
use cantrip_mechanics::effects::return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Target artifact or creature card from your graveyard" (CR 115.1): a card of either type in its controller's own graveyard.
fn artifact_or_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact, CardType::Creature])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            return_first_target_to_hand,
            "When this creature enters, return target artifact or creature card from your graveyard to your hand.",
        )
        .targets(&[target(artifact_or_creature_card_in_your_graveyard)]),
    ],
    ..oracle::RESTORATION_GEARSMITH
};
