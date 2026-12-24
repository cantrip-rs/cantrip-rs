use cantrip_api::*;
use cantrip_mechanics::{conspire, effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or enchantment card from a graveyard" (CR 115.1, 404.1): an artifact or enchantment card in any player's
/// graveyard, by the types it has there.
fn artifact_or_enchantment_card_in_a_graveyard(q: &dyn Query, _asker: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact, CardType::Enchantment])
}

/// "Return target artifact or enchantment card from a graveyard to its owner's hand." (CR 108.3, 400.3): its owner may be an opponent.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_or_enchantment_card_in_a_graveyard)], effects::return_first_target_to_hand),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::MINE_EXCAVATION
};
