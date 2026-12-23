use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(discard_cards(1)),
        library::exile_top_card_play_until_end_of_next_turn,
        "{T}, Discard a card: Exile the top card of your library. Until the end of your next turn, you may play that card.",
    )],
    ..oracle::CHASE_STEIN_RUNAWAY
};
