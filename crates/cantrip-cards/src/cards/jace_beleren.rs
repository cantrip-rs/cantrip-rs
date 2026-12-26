use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::each_player_draws_a_card, "+2: Each player draws a card."),
        ability(loyalty(-1), effects::target_players_each_draw::<1>, "\u{2212}1: Target player draws a card.").targets(&[targets::PLAYER]),
        ability(loyalty(-10), effects::target_player_mills::<20>, "\u{2212}10: Target player mills twenty cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::JACE_BELEREN
};
