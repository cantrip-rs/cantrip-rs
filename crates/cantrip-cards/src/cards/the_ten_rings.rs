use cantrip_api::*;
use cantrip_mechanics::{effects, fewer_than_cards_in_hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::draw_up_to_cards_in_hand::<10>,
        "At the beginning of your end step, if you have fewer than ten cards in hand, draw cards equal to the difference.",
    )
    .condition(fewer_than_cards_in_hand::<10>)],
    play_rules: &[PlayRule::MaximumHandSize(Some(10))],
    ..oracle::THE_TEN_RINGS
};
