use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target artifact creature card from your graveyard" (CR 115.1, 205.2): a card in your graveyard that is both a creature and an
/// artifact.
fn artifact_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact))
}

/// "When this creature enters, you may return target artifact creature card from your graveyard to your hand."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target artifact creature card from your graveyard to your hand.",
    )
    .targets(&[target(artifact_creature_card_in_your_graveyard)])],
    ..oracle::MORIOK_SCAVENGER
};
