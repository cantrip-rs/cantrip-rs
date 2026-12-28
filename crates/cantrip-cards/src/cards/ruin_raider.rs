use cantrip_api::*;
use cantrip_mechanics::{effects, raid, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::reveal_top_card_to_hand_you_lose_life_equal_to_its_mana_value,
        "Raid \u{2014} At the beginning of your end step, if you attacked this turn, reveal the top card of your library and put that card into your hand. You lose life equal to the card's mana value.",
    )
    .condition(raid::you_attacked_this_turn)],
    ..oracle::RUIN_RAIDER
};
