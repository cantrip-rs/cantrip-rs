use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you didn't lose life this turn" (CR 603.4, 119.3), an intervening "if": asked as the step begins and again as the
/// ability resolves, of everything that happened this turn, the enchantment there or not (the rulings).
fn you_lost_no_life_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::lost_life_this_turn(q, asker.controller)
}

/// "Activate only if this enchantment has four or more quest counters on it." (CR 602.5b)
fn four_or_more_quest_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Quest) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_END_STEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "At the beginning of each opponent's end step, if you didn't lose life this turn, you may put a quest counter on this enchantment. (Damage causes loss of life.)",
        )
        .condition(you_lost_no_life_this_turn),
        ability(
            cost("{1}{W}"),
            tokens::create_a_white_flying_angel,
            "{1}{W}: Create a 4/4 white Angel creature token with flying. Activate only if this enchantment has four or more quest counters on it.",
        )
        .condition(four_or_more_quest_counters),
    ],
    ..oracle::LUMINARCH_ASCENSION
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
