use cantrip_api::*;
use cantrip_mechanics::{graveyards, regenerate};
use cantrip_oracle as oracle;

/// "The top creature card of your graveyard" (CR 404.2): one card, so the payer has nothing to choose.
fn top_creature_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    graveyards::top_creature_card(q, asker.controller) == Some(card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        exile_from_graveyard_of(1, top_creature_card),
        regenerate::this_effect,
        "Exile the top creature card of your graveyard: Regenerate this creature.",
    )],
    // "The top creature card of your graveyard" (CR 404.2): its owner orders cards put there together (CR 404.3).
    reads_graveyard_order: true,
    ..oracle::ZOMBIE_SCAVENGERS
};
