use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_END_STEP, tokens::create_a_treasure, "At the beginning of each end step, if a card left your graveyard this turn, create a Treasure token.")
            .condition(history::a_card_left_your_graveyard_this_turn),
    ],
    ..oracle::RELIC_RETRIEVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
