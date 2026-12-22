use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three wish counters on it" (CR 614.1c), however it enters.
    enters: Some(effects::enters_with_counters::<{ CounterKind::Wish as usize }, 3>),
    abilities: &[ability(cost("{5}, {T}").and(remove_counters(CounterKind::Wish, 1)), library::search_for_a_card_to_hand, "{5}, {T}, Remove a wish counter from this artifact: Search your library for a card, put that card into your hand, then shuffle.")],
    ..oracle::RING_OF_THREE_WISHES
};
