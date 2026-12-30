use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

const EXILE_AND_PLAY: &str = "II, III, IV, V \u{2014} Exile the top card of your library. You may play that card this turn.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::damage_first_target::<4>, "I \u{2014} This Saga deals 4 damage to target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(2, library::exile_top_card_play_this_turn, EXILE_AND_PLAY),
        chapter(3, library::exile_top_card_play_this_turn, EXILE_AND_PLAY),
        chapter(4, library::exile_top_card_play_this_turn, EXILE_AND_PLAY),
        chapter(5, library::exile_top_card_play_this_turn, EXILE_AND_PLAY),
        chapter(6, effects::add_mana_of_kind::<{ Mana::R as u8 }, 6>, "VI \u{2014} Add six {R}.").produces_mana(),
    ],
    ..oracle::THE_FLUX
};
