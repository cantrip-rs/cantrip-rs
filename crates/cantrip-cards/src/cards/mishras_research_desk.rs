use cantrip_api::*;
use cantrip_mechanics::{library, unearth};
use cantrip_oracle as oracle;

/// "{1}, {T}, Sacrifice this artifact: Exile the top two cards of your library. Choose one of them. Until the end of your next
/// turn, you may play that card." The sacrifice is part of the cost (CR 602.2, 118.3), so the Desk is in the graveyard when the
/// exile resolves (CR 701.13a, 406.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}, {T}").and(SACRIFICE_THIS),
            library::exile_top_two_choose_one_play_until_end_of_next_turn,
            "{1}, {T}, Sacrifice this artifact: Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.",
        ),
        unearth::ability(mana("{1}{R}"), "Unearth {1}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::MISHRAS_RESEARCH_DESK
};
