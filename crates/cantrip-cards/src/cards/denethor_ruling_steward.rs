use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if a creature died under your control this turn" (CR 603.4): asked of the history, so a
/// death before Denethor arrived counts (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            tokens::create_human_soldiers::<1>,
            "At the beginning of your end step, if a creature died under your control this turn, create a 1/1 white Human Soldier creature token.",
        )
        .condition(history::a_creature_died_under_your_control_this_turn),
        ability(
            cost("{2}").and(sacrifice(1, filters::another_creature)),
            effects::each_opponent_loses_life_you_gain_life::<1>,
            "{2}, Sacrifice another creature: Each opponent loses 1 life and you gain 1 life.",
        ),
    ],
    ..oracle::DENETHOR_RULING_STEWARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
