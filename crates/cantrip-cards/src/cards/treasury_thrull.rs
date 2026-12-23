use cantrip_api::*;
use cantrip_mechanics::{effects, extort, targets, triggers};
use cantrip_oracle as oracle;

/// "Target artifact, creature, or enchantment card from your graveyard" (CR 115.1, 404.1): one of the three types is enough, and
/// the graveyard is that of the ability's controller.
fn artifact_creature_or_enchantment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact, CardType::Creature, CardType::Enchantment])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        triggered(
            triggers::THIS_ATTACKS,
            effects::may_return_first_target_to_hand,
            "Whenever this creature attacks, you may return target artifact, creature, or enchantment card from your graveyard to your hand.",
        )
        .targets(&[target(artifact_creature_or_enchantment_card_in_your_graveyard)]),
    ],
    ..oracle::TREASURY_THRULL
};
