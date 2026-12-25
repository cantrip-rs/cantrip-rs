use cantrip_api::*;
use cantrip_mechanics::{active_player_has_no_cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::draw_a_card_and_lose_1_life,
        "At the beginning of each player's upkeep, if that player has no cards in hand, you draw a card and you lose 1 life.",
    )
    .condition(active_player_has_no_cards_in_hand)],
    madness: Some(mana("{1}{B}")),
    ..oracle::ASYLUM_VISITOR
};
