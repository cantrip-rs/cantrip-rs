use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Morbid — At the beginning of each end step, if a creature died this turn, you may draw a card." (CR 207.2c, 603.4, 121.1):
/// the intervening "if" is checked at each end step and again as the trigger resolves, and any creature that died this turn
/// counts, tokens included (CR 700.4). The controller is asked whether to draw; declining draws nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::may_draw_a_card,
        "Morbid \u{2014} At the beginning of each end step, if a creature died this turn, you may draw a card.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::DEATHREAP_RITUAL
};
