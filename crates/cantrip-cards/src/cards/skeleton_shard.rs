use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact creature card from your graveyard" (CR 115.1, 205.2): a card in your graveyard that is both a creature and an
/// artifact.
fn artifact_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact))
}

/// One ability with a choice of two costs, not two abilities: either is paid, never both (CR 602.2b, 601.2b). "Return target artifact
/// creature card from your graveyard to your hand" (CR 115.1, 400.3); the target does nothing if the card has left the graveyard by
/// then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::return_first_target_to_hand, "{3}, {T} or {B}, {T}: Return target artifact creature card from your graveyard to your hand.")
        .pay_one_of(&[ExtraCost { text: "Pay {3}", cost: cost("{3}") }, ExtraCost { text: "Pay {B}", cost: cost("{B}") }])
        .targets(&[target(artifact_creature_card_in_your_graveyard)])],
    ..oracle::SKELETON_SHARD
};
