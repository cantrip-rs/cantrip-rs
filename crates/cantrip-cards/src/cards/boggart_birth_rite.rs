use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Goblin card from your graveyard" (CR 115.1, 205.3): a card in the asker's own graveyard with the Goblin subtype.
fn goblin_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Goblin])
}

/// "Return target Goblin card from your graveyard to your hand" (CR 400.3): a sorcery; the target does nothing if the card has left
/// the graveyard by then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(goblin_card_in_your_graveyard)], effects::return_first_target_to_hand),
    ..oracle::BOGGART_BIRTH_RITE
};
