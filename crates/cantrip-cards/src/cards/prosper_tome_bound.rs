use cantrip_api::*;
use cantrip_mechanics::{library::exile_top_card_play_until_end_of_next_turn, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            exile_top_card_play_until_end_of_next_turn,
            "Mystic Arcanum \u{2014} At the beginning of your end step, exile the top card of your library. Until the end of your next turn, you may play that card.",
        ),
        triggered(
            triggers::YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE,
            tokens::create_a_treasure,
            "Pact Boon \u{2014} Whenever you play a card from exile, create a Treasure token.",
        ),
    ],
    ..oracle::PROSPER_TOME_BOUND
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
