use cantrip_api::*;
use cantrip_mechanics::{class, effects, history, library, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, each opponent loses life equal to the life they lost this turn" (CR 119.3, 603.2): the
/// amount is read from this turn's history when the ability resolves.
fn each_opponent_loses_the_life_they_lost_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_lost_this_turn(g, item.controller);
    Ok(())
}

/// "When this Class becomes level 2, look at the top three cards of your library. Put one of them into your hand and the rest
/// into your graveyard" (CR 701.20e, 717.2a): the shared library helper; the Class is the source.
fn look_at_top_three_take_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // An intervening "if" (CR 603.4): asked as the end step begins and again as the ability resolves.
        triggered(
            triggers::YOUR_END_STEP,
            effects::each_opponent_loses_1_life,
            "At the beginning of your end step, if a creature died this turn, each opponent loses 1 life.",
        )
        .condition(history::a_creature_died_this_turn),
        class::level_two("{1}{B}", "{1}{B}: Level 2"),
        triggered(
            class::BECOMES_LEVEL_TWO,
            look_at_top_three_take_one,
            "When this Class becomes level 2, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.",
        ),
        class::level_three("{6}{B}", "{6}{B}: Level 3"),
        triggered(
            triggers::YOUR_END_STEP,
            each_opponent_loses_the_life_they_lost_this_turn,
            "At the beginning of your end step, each opponent loses life equal to the life they lost this turn.",
        )
        .only_if(class::level_at_least::<3>),
    ],
    ..oracle::WARLOCK_CLASS
};
