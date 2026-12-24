use cantrip_api::*;
use cantrip_mechanics::{casualty, library};
use cantrip_oracle as oracle;

/// "Search your library for a card, put it into your hand, then shuffle" (CR 701.23). Casualty 3 copies the spell (CR 702.153a,
/// 707.10); the copy searches too, and a copy has no target to change.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_a_card_to_hand),
    optional_cost: Some(casualty::optional::<3>()),
    labels: &["Cast without casualty", "Casualty 3: sacrifice a creature with power 3 or greater"],
    abilities: &[casualty::trigger("Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When you do, copy this spell.)")],
    ..oracle::ILLICIT_SHIPMENT
};
