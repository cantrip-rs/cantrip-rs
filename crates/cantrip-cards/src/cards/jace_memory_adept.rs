use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::you_draw_then_target_player_mills::<1, 1>, "+1: Draw a card. Target player mills a card.").targets(&[targets::PLAYER]),
        ability(loyalty(0), effects::target_player_mills::<10>, "0: Target player mills ten cards.").targets(&[targets::PLAYER]),
        ability(loyalty(-7), effects::target_players_each_draw::<20>, "\u{2212}7: Any number of target players each draw twenty cards.")
            .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)]),
    ],
    ..oracle::JACE_MEMORY_ADEPT
};
