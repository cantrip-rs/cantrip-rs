use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if a creature died this turn, draw a card." (CR 513.1, 603.2, 121.1): the intervening "if"
/// (CR 603.4) is `history::a_creature_died_this_turn`, asked as the end step begins and again as the trigger resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::draw_a_card,
        "At the beginning of your end step, if a creature died this turn, draw a card.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::TWINBLADE_ASSASSINS
};
