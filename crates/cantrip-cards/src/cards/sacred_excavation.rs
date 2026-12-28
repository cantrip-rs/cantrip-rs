use cantrip_api::*;
use cantrip_mechanics::{cycling, effects, targets};
use cantrip_oracle as oracle;

/// "Card with cycling from your graveyard" (CR 115.1, 702.29a, 702.29f): a card in your graveyard that has a cycling ability,
/// typecycling's included, judged as it is chosen and again as the spell resolves (CR 608.2b). Each slot takes one card.
fn card_with_cycling_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t) && t.object().is_some_and(|card| cycling::has_cycling(q, card))
}

/// "Return up to two target cards with cycling from your graveyard to your hand": `between(0, 2)` is the one slot of
/// "up to two target cards" (CR 115.1); each chosen card returns (CR 400.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(card_with_cycling_in_your_graveyard).between(0, 2)], effects::return_each_target_to_hand),
    ..oracle::SACRED_EXCAVATION
};
