use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, triggers};
use cantrip_oracle as oracle;

/// Lifelink is a core keyword. "Spells you cast from your graveyard cost {1} less to cast" (CR 601.2f, 118.7a) gives no
/// permission to cast them (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, library::search_for_a_card_to_graveyard, "When this creature enters, search your library for a card, put it into your graveyard, then shuffle.")],
    cost_changes: &[cost_reduction::spells_you_cast_from_your_graveyard_cost_less::<1>],
    ..oracle::GRAVEBREAKER_LAMIA
};
